//! Una CLI tenuta accesa fra un turno e l'altro (D462).
//!
//! La lingua che si parla con lei sta in [`nova_cervelli::accesa`], e si
//! prova da sola. Qui c'e' il processo: farlo partire, scrivergli una
//! domanda, aspettare la fine del turno, e sapere quando non c'e' piu'.
//!
//! Tre regole, tutte per non lasciare in giro un programma che agisce sul
//! computer senza nessuno che lo guarda:
//!
//! - **muore con chi la tiene.** Chi fa un turno la toglie dalla sessione e
//!   ce la rimette solo se il turno e' finito bene: se il turno viene
//!   fermato a meta', lei cade con lui, coi suoi figli (D415).
//! - **un turno ha il suo tempo**, quello della dichiarazione: oltre, si
//!   smette di aspettare e lei cade.
//! - **ferma da troppo, si spegne** ([`SPENTA_DOPO`]): accesa occupa
//!   memoria (Antigravity, misurata l'11 dicembre 2026: 200 MB), e chi non
//!   parla con NOVA da dieci minuti non deve pagarla.

use std::process::Stdio;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use nova_cervelli::accesa::{leggi, riga, Evento};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader, Lines};
use tokio::process::{Child, ChildStdin, ChildStdout};

use crate::processo::Guaio;

/// Dopo quanto tempo senza domande una CLI accesa si spegne.
pub const SPENTA_DOPO: Duration = Duration::from_secs(600);

/// Quanto di quello che la CLI scrive su stderr si tiene, per dire perche'
/// si e' chiusa.
const CODA_DEGLI_ERRORI: usize = 2000;

/// Dopo quanto si spegne, letto dall'ambiente se c'e' (le prove non
/// aspettano dieci minuti).
pub fn spenta_dopo() -> Duration {
    std::env::var("NOVA_CLI_ACCESA_S")
        .ok()
        .and_then(|s| s.parse().ok())
        .map(Duration::from_secs)
        .unwrap_or(SPENTA_DOPO)
}

/// Perche' una domanda alla CLI accesa non ha avuto risposta.
#[derive(Debug, Clone, PartialEq)]
pub enum Caduta {
    /// Il turno e' andato oltre il suo tempo.
    Troppo,
    /// Si e' chiusa prima di finire il turno: quello che ha scritto su
    /// stderr.
    Chiusa(String),
    /// Ha finito il turno con un errore, e lo dice.
    Errore(String),
}

/// La CLI accesa.
pub struct Accesa {
    figlio: Child,
    dentro: ChildStdin,
    fuori: Lines<BufReader<ChildStdout>>,
    errori: Arc<Mutex<String>>,
    /// La riga di comando con cui e' partita, e da dove: se cambia (un altro
    /// modello nel pannello, un'altra cartella) questa non va piu' bene.
    riga: Vec<String>,
    cartella: String,
    /// Quanti messaggi della conversazione ha gia' visto.
    pub visti: usize,
    usata: Instant,
    _albero: Option<nova_platform::albero::Albero>,
}

impl Accesa {
    /// Fa partire la CLI con questa riga di comando (il primo argomento e'
    /// l'eseguibile). Non aspetta che sia pronta: la prima domanda la trova
    /// su stdin quando lo e'.
    pub fn accendi(args: &[String], cartella: &str) -> Result<Accesa, Guaio> {
        let Some(mut c) = crate::processo::comando(args, cartella, &[]) else {
            return Err(Guaio::Muto("non c'e' niente da lanciare".into()));
        };
        c.stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let mut figlio = c.spawn().map_err(|e| Guaio::Muto(e.to_string()))?;
        let albero = crate::processo::albero_di(&figlio);
        let (Some(dentro), Some(fuori), Some(stderr)) = (
            figlio.stdin.take(),
            figlio.stdout.take(),
            figlio.stderr.take(),
        ) else {
            return Err(Guaio::Muto(
                "la CLI e' partita senza ingressi e uscite".into(),
            ));
        };
        // Lo stderr si legge sempre, anche se non serve: un tubo pieno che
        // nessuno svuota ferma il programma che ci scrive.
        let errori = Arc::new(Mutex::new(String::new()));
        let coda = errori.clone();
        tokio::spawn(async move {
            let mut righe = BufReader::new(stderr).lines();
            while let Ok(Some(r)) = righe.next_line().await {
                let mut e = coda.lock().unwrap();
                e.push_str(&r);
                e.push('\n');
                if e.len() > CODA_DEGLI_ERRORI {
                    let da = e.len() - CODA_DEGLI_ERRORI;
                    let da = (da..e.len())
                        .find(|i| e.is_char_boundary(*i))
                        .unwrap_or(e.len());
                    e.drain(..da);
                }
            }
        });
        Ok(Accesa {
            figlio,
            dentro,
            fuori: BufReader::new(fuori).lines(),
            errori,
            riga: args.to_vec(),
            cartella: cartella.to_string(),
            visti: 0,
            usata: Instant::now(),
            _albero: albero,
        })
    }

    /// E' partita con questa riga di comando, da questa cartella?
    pub fn e_per(&self, args: &[String], cartella: &str) -> bool {
        self.riga == args && self.cartella == cartella
    }

    /// E' ancora accesa?
    pub fn viva(&mut self) -> bool {
        matches!(self.figlio.try_wait(), Ok(None))
    }

    /// Da quanto non le si chiede niente.
    pub fn ferma_da(&self) -> Duration {
        self.usata.elapsed()
    }

    /// Una domanda, e la risposta del turno. Aspetta al piu' `secondi`.
    ///
    /// Dopo un [`Caduta`] questa CLI non si riusa: chi chiama la butta, e
    /// lei cade.
    pub async fn chiedi(&mut self, domanda: &str, secondi: u64) -> Result<String, Caduta> {
        self.usata = Instant::now();
        let turno = async {
            if self
                .dentro
                .write_all(riga(domanda).as_bytes())
                .await
                .is_err()
                || self.dentro.flush().await.is_err()
            {
                return Err(Caduta::Chiusa(self.cosa_ha_scritto()));
            }
            loop {
                match self.fuori.next_line().await {
                    Ok(Some(r)) => match leggi(&r) {
                        Evento::Fine(Ok(risposta)) => return Ok(risposta),
                        Evento::Fine(Err(e)) => return Err(Caduta::Errore(e)),
                        Evento::Pronta | Evento::Pezzo(_) | Evento::Altro => {}
                    },
                    // Lo stdout si e' chiuso: non c'e' piu'. Un attimo,
                    // perche' quello che ha scritto su stderr arrivi.
                    Ok(None) | Err(_) => {
                        tokio::time::sleep(Duration::from_millis(100)).await;
                        return Err(Caduta::Chiusa(self.cosa_ha_scritto()));
                    }
                }
            }
        };
        let esito = tokio::time::timeout(Duration::from_secs(secondi.max(1)), turno)
            .await
            .unwrap_or(Err(Caduta::Troppo));
        self.usata = Instant::now();
        esito
    }

    fn cosa_ha_scritto(&self) -> String {
        self.errori.lock().unwrap().trim().to_string()
    }
}

#[cfg(test)]
mod prove {
    use super::*;

    /// Una CLI finta in `sh`: a ogni riga che riceve risponde con un evento
    /// di fine turno, contando i turni; a «muori» si chiude scrivendo su
    /// stderr, a «errore» finisce il turno con un errore, a «dormi» non
    /// risponde.
    fn finta() -> Vec<String> {
        let copione = r#"n=0
echo '{"event":"init","init":{}}'
while IFS= read -r riga; do
  n=$((n+1))
  case "$riga" in
    *muori*) echo "non ce la faccio" >&2; exit 3;;
    *errore*) echo '{"event":"result","result":{"status":"ERROR","error":"quota finita"}}';;
    *dormi*) sleep 30;;
    *) echo '{"event":"step_update","step_update":{"step_type":"agent_response","text_delta":"tur"}}'
       echo "{\"event\":\"result\",\"result\":{\"status\":\"SUCCESS\",\"response\":\"turno $n\"}}";;
  esac
done"#;
        vec!["/bin/sh".into(), "-c".into(), copione.into()]
    }

    #[tokio::test]
    async fn resta_accesa_e_risponde_a_una_domanda_dopo_l_altra() {
        if !cfg!(unix) {
            return;
        }
        let mut a = Accesa::accendi(&finta(), "").unwrap();
        assert!(a.viva());
        assert!(a.e_per(&finta(), "") && !a.e_per(&finta(), "/tmp"));
        assert!(!a.e_per(&["/bin/sh".into()], ""));
        assert_eq!(a.chiedi("uno", 10).await, Ok("turno 1".into()));
        // Lo stesso programma, non uno nuovo: lo dice il suo conto.
        assert_eq!(
            a.chiedi("due\ncon un a capo", 10).await,
            Ok("turno 2".into())
        );
        assert!(a.viva());
        assert!(a.ferma_da() < Duration::from_secs(5));
        // Un errore del turno arriva com'e', e lei e' ancora li'.
        assert_eq!(
            a.chiedi("errore", 10).await,
            Err(Caduta::Errore("quota finita".into()))
        );
    }

    #[tokio::test]
    async fn se_si_chiude_a_meta_turno_dice_cosa_ha_scritto() {
        if !cfg!(unix) {
            return;
        }
        let mut a = Accesa::accendi(&finta(), "").unwrap();
        assert_eq!(
            a.chiedi("muori", 10).await,
            Err(Caduta::Chiusa("non ce la faccio".into()))
        );
        tokio::time::sleep(Duration::from_millis(200)).await;
        assert!(!a.viva());
        // E a una che non c'e' piu' non si riesce a chiedere.
        assert!(matches!(
            a.chiedi("ci sei?", 5).await,
            Err(Caduta::Chiusa(_))
        ));
    }

    #[tokio::test]
    async fn un_turno_che_dura_troppo_si_smette_di_aspettarlo_e_buttata_cade() {
        if !cfg!(unix) {
            return;
        }
        let mut a = Accesa::accendi(&finta(), "").unwrap();
        let pid = a.figlio.id().unwrap();
        let quando = Instant::now();
        assert_eq!(a.chiedi("dormi", 1).await, Err(Caduta::Troppo));
        assert!(quando.elapsed() < Duration::from_secs(10));
        drop(a);
        // Buttata, il programma non c'e' piu'.
        let finito = Instant::now() + Duration::from_secs(5);
        while std::path::Path::new(&format!("/proc/{pid}")).exists() && Instant::now() < finito {
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        let stato = std::fs::read_to_string(format!("/proc/{pid}/stat")).unwrap_or_default();
        assert!(
            stato.is_empty() || stato.contains(") Z "),
            "il programma e' ancora vivo: {stato}"
        );
    }

    #[tokio::test]
    async fn un_programma_che_non_c_e_non_si_accende() {
        assert!(matches!(
            Accesa::accendi(&["non-esiste-questo-programma-qui".into()], ""),
            Err(Guaio::Muto(_))
        ));
        assert!(matches!(Accesa::accendi(&[], ""), Err(Guaio::Muto(_))));
    }

    #[test]
    fn si_spegne_dopo_dieci_minuti_se_l_ambiente_non_dice_altro() {
        assert_eq!(SPENTA_DOPO, Duration::from_secs(600));
    }
}
