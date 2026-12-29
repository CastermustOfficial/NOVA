//! Gemini Live nel demone: la conversazione a voce dal vivo (D386).
//!
//! Il protocollo sta in `nova-live`; il microfono e l'altoparlante in
//! `nova_voce::dal_vivo`. Qui c'e' chi li mette insieme:
//!
//! - **quando**: dopo la parola di risveglio, se nel pannello la
//!   conversazione e' «Gemini Live» ([`scelte`], [`pronta`]). Il nome si
//!   riconosce ancora sul PC, con whisper: fino a «Nova» non esce niente;
//! - **la sessione** ([`conversa`]): il microfono va al server a pezzi da
//!   100 ms, la voce torna e si suona mentre arriva; se l'utente parla sopra
//!   la coda si butta; le trascrizioni dei due versi diventano eventi, e la
//!   chat le mostra;
//! - **le funzioni di NOVA**: `chiedi_a_nova` fa un turno di NOVA, nella
//!   conversazione di sempre, senza fermare la voce; `chiudi_conversazione`
//!   chiude con «fine» o «pausa»; `ferma_tutto` e' il «fermati» di Nova;
//! - **la durata**: un collegamento dura circa dieci minuti, e la
//!   conversazione continua su quello dopo con la maniglia di ripresa. Un
//!   minuto senza niente da nessuna parte la mette in pausa, come la
//!   conversazione classica.
//!
//! La voce esce dal PC: e' un cervello di fuori, scelto apposta, mai di
//! serie. Con «solo sul PC» acceso non parte.

use std::sync::Arc;
use std::time::{Duration, Instant};

use anyhow::{anyhow, Result};
use async_trait::async_trait;
use futures_util::{SinkExt, StreamExt};
use nova_live::{Apertura, Chiusura, DalServer};
use serde_json::{json, Value};
use tokio::sync::mpsc;
use tokio_tungstenite::tungstenite::Message;

use crate::bus::Bus;

/// Quanto si aspetta il server all'apertura.
const ATTESA_APERTURA: Duration = Duration::from_secs(15);

/// Dopo quanto silenzio, da tutte e due le parti, la conversazione va in
/// pausa: lo stesso minuto della conversazione classica (`risveglio`).
pub const INATTIVITA: Duration = Duration::from_secs(60);

/// Chiesta la chiusura, quanto si lascia finire il saluto.
const CODA_DEL_SALUTO: Duration = Duration::from_millis(1500);

/// Quanto si aspetta la risposta di NOVA quando il modello ha chiesto di
/// chiudere con una richiesta ancora in corso (D459): cinque minuti. Oltre,
/// si chiude comunque.
pub const ATTESA_DI_NOVA_ALLA_CHIUSURA: Duration = Duration::from_secs(300);

/// Consegnata al modello la risposta di NOVA, quanto gli si lascia per
/// cominciare a dirla prima di chiudere, se aveva chiesto di chiudere.
const ATTESA_CHE_LA_DICA: Duration = Duration::from_secs(10);

/// Dopo quanto di attesa muta parte il primo segnale, e ogni quanto si
/// ripete (D459): chi aspetta a voce, lontano dallo schermo, deve sentire che
/// NOVA sta lavorando.
pub const PRIMO_SEGNALE_D_ATTESA: Duration = Duration::from_secs(4);
pub const OGNI_SEGNALE_D_ATTESA: Duration = Duration::from_secs(8);

/// Il conto di una conversazione dal vivo (D459): quanto e' durata, quanti
/// turni, quante richieste a NOVA, chi l'ha chiusa. Niente di quello che si
/// e' detto. Finisce nel registro e nell'evento `voce.live.finita`.
///
/// Il 29 novembre una conversazione dal tablet si e' chiusa con una ricerca
/// in corso, e dal registro non si capiva ne' chi l'avesse chiusa ne' cosa
/// stesse aspettando: c'erano solo l'inizio e la fine.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Conto {
    pub turni: u32,
    pub richieste: u32,
    pub risposte: u32,
    pub interruzioni: u32,
    pub segnali_d_attesa: u32,
    /// Le richieste a NOVA ancora in corso quando la conversazione e' finita:
    /// la loro risposta non l'ha detta nessuno.
    pub in_corso_alla_fine: usize,
    /// «modello» (ha chiamato la funzione che chiude), «silenzio» (un minuto
    /// senza che nessuno parli), o vuoto se e' finita per un errore.
    pub chiusa_da: &'static str,
}

/// Quante volte si riprova un collegamento caduto, con la maniglia.
const RIPRESE_MASSIME: u32 = 3;

/// Cosa ha scelto l'utente, dalla configurazione.
#[derive(Debug, Clone, PartialEq)]
pub struct Scelte {
    /// Nel pannello la conversazione e' «Gemini Live».
    pub attiva: bool,
    pub chiave: String,
    pub voce: String,
    pub modello: String,
    /// Con le cuffie: l'utente puo' parlare sopra la voce.
    pub interrompibile: bool,
    /// «Solo sul PC» acceso: la voce non puo' uscire.
    pub solo_locale: bool,
    pub lingua: String,
    /// La pulizia del microfono (D446): via il rumore, e silenzio vero
    /// quando nessuno parla. Di serie accesa.
    pub pulisci: bool,
}

fn testo(cfg: &Value, sezione: &str, campo: &str) -> String {
    cfg.get(sezione)
        .and_then(|s| s.get(campo))
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string()
}

/// Le scelte dalla configurazione. La chiave nell'ambiente
/// (`GEMINI_API_KEY`, poi `GOOGLE_API_KEY`) ha la precedenza, come per
/// ElevenLabs.
pub fn scelte(cfg: &Value, ambiente: &dyn Fn(&str) -> Option<String>) -> Scelte {
    let chiave = ["GEMINI_API_KEY", "GOOGLE_API_KEY"]
        .iter()
        .filter_map(|n| ambiente(n))
        .map(|k| k.trim().to_string())
        .find(|k| !k.is_empty())
        .unwrap_or_else(|| testo(cfg, "voice", "live_api_key"));
    Scelte {
        attiva: testo(cfg, "voice", "conversazione") == "gemini_live",
        chiave,
        voce: nova_live::voce_valida(&testo(cfg, "voice", "live_voce")).to_string(),
        modello: {
            let m = testo(cfg, "voice", "live_modello");
            if m.is_empty() {
                nova_live::MODELLO_LIVE.to_string()
            } else {
                m
            }
        },
        interrompibile: cfg
            .get("voice")
            .and_then(|v| v.get("live_interrompibile"))
            .and_then(Value::as_bool)
            .unwrap_or(false),
        solo_locale: crate::dalla_configurazione::scala(cfg).solo_locale,
        lingua: {
            let l = testo(cfg, "ui", "lingua");
            if l.is_empty() {
                "it".into()
            } else {
                l
            }
        },
        pulisci: cfg
            .get("voice")
            .and_then(|v| v.get("pulizia_microfono"))
            .and_then(Value::as_bool)
            .unwrap_or(true),
    }
}

/// Se si puo' aprire una sessione, e se no perche'. Non guarda se nel
/// pannello e' scelta: la prova delle voci si fa anche prima di sceglierla.
pub fn si_puo(s: &Scelte) -> Result<(), String> {
    if s.solo_locale {
        return Err(
            "«solo sul PC» (brains.routing.solo_locale) e' acceso, e Gemini Live \
                    parla da fuori: la voce resta quella del PC"
                .into(),
        );
    }
    if s.chiave.is_empty() {
        return Err(
            "manca la chiave della Gemini API: si mette nel pannello, nella voce, o \
                    in GEMINI_API_KEY"
                .into(),
        );
    }
    Ok(())
}

/// Se dopo il risveglio la conversazione va a Gemini Live.
pub fn pronta(s: &Scelte) -> Result<(), String> {
    if !s.attiva {
        return Err("nel pannello la conversazione e' quella classica".into());
    }
    si_puo(s)
}

/// L'indirizzo, con la chiave. La variabile d'ambiente serve alle prove,
/// che parlano con un server finto.
fn indirizzo(s: &Scelte) -> String {
    let base = std::env::var("NOVA_LIVE_INDIRIZZO")
        .ok()
        .filter(|u| !u.trim().is_empty())
        .unwrap_or_else(|| nova_live::INDIRIZZO.to_string());
    let separatore = if base.contains('?') { '&' } else { '?' };
    format!("{base}{separatore}key={}", s.chiave)
}

/// Dove suona la voce.
pub trait Bocca: Send + Sync {
    /// Un pezzo di voce a 24 kHz.
    fn suona(&self, pcm: &[i16]);
    /// Butta la coda: l'utente ha parlato sopra.
    fn zitta(&self);
    /// Quanta voce resta da suonare.
    fn in_coda_ms(&self) -> u64;
}

impl Bocca for nova_voce::dal_vivo::Altoparlante {
    fn suona(&self, pcm: &[i16]) {
        let v: Vec<f32> = pcm.iter().map(|c| *c as f32 / 32768.0).collect();
        nova_voce::dal_vivo::Altoparlante::suona(self, &v, nova_live::FREQUENZA_USCITA);
    }
    fn zitta(&self) {
        nova_voce::dal_vivo::Altoparlante::zitta(self);
    }
    fn in_coda_ms(&self) -> u64 {
        nova_voce::dal_vivo::Altoparlante::in_coda_ms(self)
    }
}

/// Cosa sa fare NOVA per la voce.
#[async_trait]
pub trait Mani: Send + Sync {
    /// Un turno di NOVA: torna la risposta.
    async fn chiedi(&self, richiesta: &str) -> Result<String, String>;
    /// Il «fermati»: quante cose ha fermato.
    fn ferma(&self) -> usize;
}

/// Le mani vere: il turno di Nova, nella conversazione di sempre (quella
/// della chat e della voce classica), con la postilla della voce.
pub struct ManiDiNova {
    pub server: Arc<crate::server::Server>,
}

#[async_trait]
impl Mani for ManiDiNova {
    async fn chiedi(&self, richiesta: &str) -> Result<String, String> {
        crate::agente::fai_un_turno(&self.server, richiesta, "", false, true, "")
            .await
            .map(|v| {
                v.get("risposta")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string()
            })
            .map_err(|e| e.to_string())
    }

    fn ferma(&self) -> usize {
        crate::interruzione::ferma(&self.server.ctx.bus)
    }
}

/// Quanto di un errore di NOVA finisce nel registro, al piu'.
const CARATTERI_DEL_MOTIVO: usize = 200;

/// Perche' NOVA non ha potuto rispondere, per il registro (D461): la prima
/// riga dell'errore, accorciata. E' quello che dice il cervello o il
/// programma che non e' partito («il modello tale non c'e'», «la quota e'
/// finita»), non quello che si dice in casa: senza, il primo dicembre nove
/// richieste di fila sono fallite e nel registro c'era scritto solo che
/// erano fallite.
fn motivo_per_il_registro(errore: &str) -> String {
    let riga = errore
        .lines()
        .map(str::trim)
        .find(|r| !r.is_empty())
        .unwrap_or("");
    if riga.chars().count() <= CARATTERI_DEL_MOTIVO {
        return riga.to_string();
    }
    let mut corta: String = riga.chars().take(CARATTERI_DEL_MOTIVO).collect();
    corta.push('…');
    corta
}

/// Il risultato di una funzione di NOVA, pronto da mandare.
struct Risultato {
    chiamata: nova_live::Chiamata,
    valore: Value,
}

/// L'orb: parla, ascolta, pensa.
fn orb(bus: &Bus, stato: &str) {
    bus.emit("stato.cambiato", json!({ "stato": stato }));
}

/// Una conversazione dal vivo, dall'apertura alla chiusura.
///
/// `microfono` porta pezzi da 100 ms a 16 kHz, gia' col guadagno. `primo`
/// e' quello che l'utente ha detto insieme al nome, se ha detto altro; se
/// no il modello saluta, e `riprende` dice se dopo una pausa. `aperta`
/// diventa vera quando il server ha aperto la sessione: chi chiama sa cosi'
/// se un errore e' arrivato prima di cominciare o a conversazione avviata.
pub async fn conversa(
    s: &Scelte,
    microfono: mpsc::Receiver<Vec<i16>>,
    bocca: Arc<dyn Bocca>,
    mani: Arc<dyn Mani>,
    bus: Bus,
    primo: Option<String>,
    riprende: bool,
    aperta: &mut bool,
) -> Result<Chiusura> {
    let inizio = Instant::now();
    let mut conto = Conto::default();
    let esito = conversa_dentro(
        s,
        microfono,
        bocca,
        mani,
        bus.clone(),
        primo,
        riprende,
        aperta,
        &mut conto,
    )
    .await;
    let come = match &esito {
        Ok(Chiusura::Fine) => "fine",
        Ok(Chiusura::Pausa) => "pausa",
        Err(_) => "errore",
    };
    let durata_s = inizio.elapsed().as_secs();
    tracing::info!(
        come,
        chiusa_da = conto.chiusa_da,
        durata_s,
        turni = conto.turni,
        richieste = conto.richieste,
        risposte = conto.risposte,
        interruzioni = conto.interruzioni,
        in_corso = conto.in_corso_alla_fine,
        "dal vivo: finita"
    );
    bus.emit(
        "voce.live.finita",
        json!({
            "come": come,
            "chiusa_da": conto.chiusa_da,
            "durata_s": durata_s,
            "turni": conto.turni,
            "richieste": conto.richieste,
            "risposte": conto.risposte,
            "interruzioni": conto.interruzioni,
            "segnali_d_attesa": conto.segnali_d_attesa,
            "in_corso_alla_fine": conto.in_corso_alla_fine,
        }),
    );
    esito
}

/// La conversazione vera e propria; [`conversa`] ci mette intorno il conto.
#[allow(clippy::too_many_arguments)]
async fn conversa_dentro(
    s: &Scelte,
    mut microfono: mpsc::Receiver<Vec<i16>>,
    bocca: Arc<dyn Bocca>,
    mani: Arc<dyn Mani>,
    bus: Bus,
    primo: Option<String>,
    riprende: bool,
    aperta: &mut bool,
    conto: &mut Conto,
) -> Result<Chiusura> {
    si_puo(s).map_err(|e| anyhow!(e))?;
    let (risultati_tx, mut risultati_rx) = mpsc::unbounded_channel::<Risultato>();
    let mut ripresa: Option<String> = None;
    let mut riprese = 0u32;
    let mut aperta_da: Instant;
    // La prima cosa da scrivere al modello, e se e' una frase dell'utente
    // (che allora va nella chat come detta da lui).
    let mut primo: Option<(String, bool)> = Some(match primo.filter(|p| !p.trim().is_empty()) {
        Some(p) => (p, true),
        None => (nova_live::appena_chiamata(riprende), false),
    });
    let mut ultimo_attivo = Instant::now();
    let mut ultima_voce: Option<Instant> = None;
    // L'ultima volta che l'altoparlante aveva ancora voce da suonare: la voce
    // arriva piu' in fretta di come si suona, e il microfono riparte dopo
    // che e' finita di suonare, non di arrivare.
    let mut ultima_parola: Option<Instant> = None;
    let mut chiusura: Option<(Chiusura, Instant)> = None;
    let mut in_corso: Vec<String> = Vec::new();
    let mut annullate: Vec<String> = Vec::new();
    let mut sentito = String::new();
    let mut detto = String::new();
    let mut parla = false;
    // Per il conto e per l'attesa (D459): quando e' partita ogni richiesta a
    // NOVA, l'ultima volta che si e' sentito qualcuno, quando e' stata
    // consegnata al modello l'ultima risposta, e fino a quando suona il
    // segnale d'attesa.
    let mut partite: Vec<(String, Instant)> = Vec::new();
    let mut ultimo_sentito: Option<Instant> = None;
    let mut consegnata: Option<Instant> = None;
    let mut attesa_da: Option<Instant> = None;
    let mut ultimo_segnale: Option<Instant> = None;
    let mut segnale_fino: Option<Instant> = None;

    'collegamenti: loop {
        let (ws, _) = tokio::time::timeout(
            ATTESA_APERTURA,
            tokio_tungstenite::connect_async(indirizzo(s)),
        )
        .await
        .map_err(|_| anyhow!("Gemini Live non risponde"))?
        // L'errore non porta l'indirizzo: dentro c'e' la chiave.
        .map_err(|e| {
            anyhow!(
                "Gemini Live non si collega: {}",
                senza_chiave(&e.to_string(), &s.chiave)
            )
        })?;
        let (mut verso, mut da) = ws.split();
        let apertura = Apertura {
            modello: s.modello.clone(),
            voce: s.voce.clone(),
            istruzioni: nova_live::istruzioni(&s.lingua),
            funzioni: nova_live::funzioni(),
            ripresa: ripresa.clone(),
            lingua: s.lingua.clone(),
        };
        verso
            .send(Message::Text(
                nova_live::setup(&apertura).to_string().into(),
            ))
            .await?;
        // Si aspetta il «pronto»; intanto si legge quel che arriva.
        let scadenza = Instant::now() + ATTESA_APERTURA;
        loop {
            let resto = scadenza.saturating_duration_since(Instant::now());
            let m = tokio::time::timeout(resto, da.next())
                .await
                .map_err(|_| anyhow!("Gemini Live non ha aperto la sessione"))?;
            let Some(m) = m else {
                return Err(anyhow!("Gemini Live ha chiuso prima di aprire la sessione"));
            };
            let m =
                m.map_err(|e| anyhow!("Gemini Live: {}", senza_chiave(&e.to_string(), &s.chiave)))?;
            let pezzi = match testo_del_messaggio(m) {
                Some(t) => nova_live::leggi(&t),
                None => continue,
            };
            if let Some(e) = pezzi.iter().find_map(|p| match p {
                DalServer::Errore(e) => Some(e.clone()),
                _ => None,
            }) {
                return Err(anyhow!("Gemini Live: {e}"));
            }
            if pezzi.contains(&DalServer::Pronto) {
                *aperta = true;
                aperta_da = Instant::now();
                break;
            }
        }
        bus.emit(
            "voce.live.aperta",
            json!({ "voce": s.voce, "ripresa": ripresa.is_some() }),
        );
        if let Some((p, dell_utente)) = primo.take() {
            if dell_utente {
                sentito.push_str(p.trim());
            }
            verso
                .send(Message::Text(
                    nova_live::ingresso_testo(&p).to_string().into(),
                ))
                .await?;
        }
        orb(&bus, "ascolto");

        let mut battito = tokio::time::interval(Duration::from_millis(100));
        loop {
            tokio::select! {
                pezzo = microfono.recv() => {
                    let Some(pezzo) = pezzo else {
                        return Err(anyhow!("il microfono si e' chiuso"));
                    };
                    let parla_ora = bocca.in_coda_ms() > 0;
                    if parla_ora {
                        ultima_parola = Some(Instant::now());
                    }
                    let tace_da = ultima_parola
                        .map(|t| t.elapsed().as_millis() as u64)
                        .unwrap_or(u64::MAX);
                    if nova_live::manda_il_microfono(s.interrompibile, parla_ora, tace_da)
                        && chiusura.is_none()
                    {
                        verso
                            .send(Message::Text(nova_live::ingresso_audio(&pezzo).to_string().into()))
                            .await?;
                    }
                }
                m = da.next() => {
                    let Some(m) = m else {
                        // Il collegamento e' caduto: si riprende la stessa
                        // conversazione su uno nuovo, se si puo'.
                        if si_riprende(&mut riprese, aperta_da, ripresa.is_some()) {
                            continue 'collegamenti;
                        }
                        return Err(anyhow!("Gemini Live ha chiuso il collegamento"));
                    };
                    let m = match m {
                        Ok(m) => m,
                        Err(e) => {
                            if si_riprende(&mut riprese, aperta_da, ripresa.is_some()) {
                                continue 'collegamenti;
                            }
                            return Err(anyhow!("Gemini Live: {}", senza_chiave(&e.to_string(), &s.chiave)));
                        }
                    };
                    if let Message::Close(c) = &m {
                        if si_riprende(&mut riprese, aperta_da, ripresa.is_some()) {
                            continue 'collegamenti;
                        }
                        let perche = c.as_ref().map(|c| c.reason.to_string()).unwrap_or_default();
                        return Err(anyhow!("Gemini Live ha chiuso il collegamento: {perche}"));
                    }
                    let Some(t) = testo_del_messaggio(m) else { continue };
                    for pezzo in nova_live::leggi(&t) {
                        match pezzo {
                            DalServer::Voce(pcm) => {
                                bocca.suona(&pcm);
                                ultima_voce = Some(Instant::now());
                                ultimo_attivo = Instant::now();
                            }
                            DalServer::Interrotto => {
                                bocca.zitta();
                                conto.interruzioni += 1;
                                tracing::info!(in_corso = in_corso.len(), "dal vivo: interrotta");
                                bus.emit("voce.live.interrotta", json!({}));
                            }
                            DalServer::Sentito(t) => {
                                sentito.push_str(&t);
                                ultimo_attivo = Instant::now();
                                ultimo_sentito = Some(Instant::now());
                            }
                            DalServer::Detto(t) => detto.push_str(&t),
                            DalServer::TurnoFinito => {
                                conto.turni += 1;
                                tracing::info!(
                                    sentiti = sentito.trim().chars().count(),
                                    detti = detto.trim().chars().count(),
                                    in_corso = in_corso.len(),
                                    "dal vivo: turno"
                                );
                                if !sentito.trim().is_empty() || !detto.trim().is_empty() {
                                    bus.emit("voce.live.turno", json!({
                                        "utente": sentito.trim(),
                                        "nova": detto.trim(),
                                    }));
                                }
                                sentito.clear();
                                detto.clear();
                            }
                            DalServer::Chiamate(cc) => {
                                ultimo_attivo = Instant::now();
                                for c in cc {
                                    match c.nome.as_str() {
                                        nova_live::CHIEDI_A_NOVA => {
                                            let Some(r) = nova_live::richiesta(&c.argomenti) else {
                                                let _ = risultati_tx.send(Risultato {
                                                    chiamata: c,
                                                    valore: json!({ "errore": "manca la richiesta" }),
                                                });
                                                continue;
                                            };
                                            bus.emit("voce.live.chiede", json!({ "richiesta": r }));
                                            in_corso.push(c.id.clone());
                                            partite.push((c.id.clone(), Instant::now()));
                                            attesa_da.get_or_insert_with(Instant::now);
                                            conto.richieste += 1;
                                            conto.in_corso_alla_fine = in_corso.len();
                                            tracing::info!(
                                                caratteri = r.chars().count(),
                                                in_corso = in_corso.len(),
                                                "dal vivo: chiede a NOVA"
                                            );
                                            let (mani, tx) = (mani.clone(), risultati_tx.clone());
                                            tokio::spawn(async move {
                                                let valore = match mani.chiedi(&r).await {
                                                    Ok(risposta) => json!({ "risposta": risposta }),
                                                    Err(e) => {
                                                        tracing::warn!(
                                                            motivo = %motivo_per_il_registro(&e),
                                                            "dal vivo: NOVA non ci e' riuscita"
                                                        );
                                                        json!({ "errore": e })
                                                    }
                                                };
                                                if tx.send(Risultato { chiamata: c, valore }).is_err() {
                                                    // La conversazione e' finita prima (un errore, la linea
                                                    // caduta): questa risposta non la dice nessuno.
                                                    tracing::warn!(
                                                        "dal vivo: la risposta di NOVA e' arrivata a conversazione finita"
                                                    );
                                                }
                                            });
                                        }
                                        nova_live::FERMA => {
                                            let quante = mani.ferma();
                                            let _ = risultati_tx.send(Risultato {
                                                chiamata: c,
                                                valore: json!({ "fermate": quante }),
                                            });
                                        }
                                        nova_live::ORA => {
                                            // L'ora la sa il PC, subito: non
                                            // passa da NOVA (D464).
                                            let t = nova_platform::orologio::adesso();
                                            let _ = risultati_tx.send(Risultato {
                                                chiamata: c,
                                                valore: ora_del_pc(t, nova_platform::fuso_secondi(t)),
                                            });
                                        }
                                        nova_live::CHIUDI => {
                                            let come = nova_live::chiusura(&c.argomenti);
                                            // Chi l'ha chiesto, e in che
                                            // momento: se nessuno parlava da
                                            // un pezzo, o c'era una richiesta
                                            // in corso, il modello ha chiuso
                                            // su qualcosa che non era un saluto.
                                            tracing::info!(
                                                ?come,
                                                in_corso = in_corso.len(),
                                                sentito_da_s = ultimo_sentito.map(|t| t.elapsed().as_secs()),
                                                "dal vivo: il modello chiede di chiudere"
                                            );
                                            conto.chiusa_da = "modello";
                                            chiusura = Some((come, Instant::now()));
                                            let _ = risultati_tx.send(Risultato {
                                                chiamata: c,
                                                valore: json!({ "ok": true }),
                                            });
                                        }
                                        altro => {
                                            let _ = risultati_tx.send(Risultato {
                                                valore: json!({ "errore": format!("«{altro}» non e' una funzione di NOVA") }),
                                                chiamata: c,
                                            });
                                        }
                                    }
                                }
                            }
                            DalServer::Annullate(ids) => {
                                in_corso.retain(|i| !ids.contains(i));
                                conto.in_corso_alla_fine = in_corso.len();
                                annullate.extend(ids);
                            }
                            DalServer::Ripresa(h) => ripresa = Some(h),
                            DalServer::StaPerChiudere(_) => {
                                // Il server chiudera' fra poco: ci si sposta su
                                // un collegamento nuovo adesso, con la
                                // maniglia, invece di aspettare che cada.
                                if si_riprende(&mut riprese, aperta_da, ripresa.is_some()) {
                                    let _ = verso.close().await;
                                    continue 'collegamenti;
                                }
                            }
                            DalServer::Errore(e) => return Err(anyhow!("Gemini Live: {e}")),
                            DalServer::Pronto => {}
                        }
                    }
                }
                r = risultati_rx.recv() => {
                    let Some(r) = r else { continue };
                    in_corso.retain(|i| i != &r.chiamata.id);
                    let dopo_s = partite
                        .iter()
                        .position(|(id, _)| id == &r.chiamata.id)
                        .map(|k| partite.remove(k).1.elapsed().as_secs());
                    if in_corso.is_empty() {
                        attesa_da = None;
                    }
                    conto.in_corso_alla_fine = in_corso.len();
                    if annullate.contains(&r.chiamata.id) {
                        tracing::info!(dopo_s, "dal vivo: risposta di NOVA a una richiesta annullata");
                        continue;
                    }
                    // Solo le risposte di NOVA a una richiesta: «chiudi» e
                    // «ferma» passano di qui anche loro, ma non c'e' niente
                    // da raccontare.
                    if dopo_s.is_some() {
                        conto.risposte += 1;
                        tracing::info!(
                            dopo_s,
                            errore = r.valore.get("errore").is_some(),
                            in_chiusura = chiusura.is_some(),
                            "dal vivo: NOVA ha risposto"
                        );
                        // Se il modello aveva gia' chiesto di chiudere, la
                        // chiusura aspetta che dica questa risposta (D459).
                        if let Some((_, quando)) = chiusura.as_mut() {
                            consegnata = Some(Instant::now());
                            *quando = Instant::now();
                        }
                    }
                    ultimo_attivo = Instant::now();
                    verso
                        .send(Message::Text(
                            nova_live::risposta_funzione(&r.chiamata, r.valore).to_string().into(),
                        ))
                        .await?;
                }
                _ = battito.tick() => {
                    let parla_ora = bocca.in_coda_ms() > 0;
                    // Il segnale d'attesa passa dalla bocca, ma non e' NOVA
                    // che parla: l'orb resta su «penso».
                    let e_il_segnale = segnale_fino.is_some_and(|t| Instant::now() < t);
                    let parla_davvero = parla_ora && !e_il_segnale;
                    if parla_davvero != parla {
                        parla = parla_davvero;
                        orb(&bus, if parla { "parlo" } else if in_corso.is_empty() { "ascolto" } else { "penso" });
                    }
                    // Mentre NOVA lavora e nessuno parla, un segnale ogni
                    // tanto (D459): se no dal tablet, senza guardare l'orb,
                    // un'attesa di due minuti sembra un blocco.
                    if in_corso.is_empty() {
                        attesa_da = None;
                    }
                    if let Some(da_quando) = attesa_da {
                        let tocca = match ultimo_segnale {
                            None => da_quando.elapsed() >= PRIMO_SEGNALE_D_ATTESA,
                            Some(u) => u.elapsed() >= OGNI_SEGNALE_D_ATTESA,
                        };
                        let tace = ultima_voce.map_or(true, |t| t.elapsed() >= CODA_DEL_SALUTO);
                        if tocca && !parla_ora && tace {
                            let nota = nova_live::segnale_d_attesa();
                            segnale_fino = Some(
                                Instant::now()
                                    + Duration::from_millis(
                                        nota.len() as u64 * 1000 / nova_live::FREQUENZA_USCITA as u64
                                            + 900,
                                    ),
                            );
                            bocca.suona(&nota);
                            ultimo_segnale = Some(Instant::now());
                            conto.segnali_d_attesa += 1;
                        }
                    } else {
                        ultimo_segnale = None;
                    }
                    if let Some((come, quando)) = chiusura {
                        if !in_corso.is_empty() {
                            // Il modello ha chiesto di chiudere mentre NOVA
                            // sta ancora lavorando per lui (D459): si
                            // aspetta la risposta e gliela si fa dire. Il
                            // 29 novembre una ricerca e' finita un minuto e
                            // mezzo dopo la chiusura, e non l'ha sentita
                            // nessuno.
                            if quando.elapsed() >= ATTESA_DI_NOVA_ALLA_CHIUSURA {
                                let _ = verso.close().await;
                                return Ok(come);
                            }
                        } else {
                            // Una risposta appena consegnata il modello deve
                            // ancora dirla: si aspetta che cominci.
                            let l_ha_detta = consegnata.map_or(true, |c| {
                                ultima_voce.is_some_and(|v| v > c)
                                    || c.elapsed() >= ATTESA_CHE_LA_DICA
                            });
                            // Si lascia finire il saluto: niente voce in
                            // coda, e niente voce nuova da un po'.
                            let zitto = ultima_voce.map_or(true, |t| t.elapsed() >= CODA_DEL_SALUTO);
                            if l_ha_detta
                                && !parla_ora
                                && zitto
                                && quando.elapsed() >= Duration::from_millis(300)
                            {
                                let _ = verso.close().await;
                                return Ok(come);
                            }
                            // Il saluto ha quindici secondi; una risposta di
                            // NOVA da raccontare, finche' il modello parla.
                            if consegnata.is_none() && quando.elapsed() >= Duration::from_secs(15) {
                                let _ = verso.close().await;
                                return Ok(come);
                            }
                        }
                    }
                    if !parla_ora && in_corso.is_empty() && ultimo_attivo.elapsed() >= INATTIVITA {
                        tracing::info!("dal vivo: un minuto di silenzio, in pausa");
                        conto.chiusa_da = "silenzio";
                        let _ = verso.close().await;
                        return Ok(Chiusura::Pausa);
                    }
                }
            }
        }
    }
}

/// Se si riprende la conversazione su un collegamento nuovo. Servono la
/// maniglia e un conto di riprese non esaurito; un collegamento rimasto in
/// piedi almeno un minuto azzera il conto. Cosi' una conversazione lunga
/// cambia collegamento ogni dieci minuti quante volte serve, e un server che
/// chiude appena aperto non fa girare NOVA in tondo.
fn si_riprende(riprese: &mut u32, aperta_da: Instant, maniglia: bool) -> bool {
    if aperta_da.elapsed() >= Duration::from_secs(60) {
        *riprese = 0;
    }
    if !maniglia || *riprese >= RIPRESE_MASSIME {
        return false;
    }
    *riprese += 1;
    true
}

/// Il testo di un messaggio della websocket: il server manda il JSON a
/// volte come testo e a volte come binario.
fn testo_del_messaggio(m: Message) -> Option<String> {
    match m {
        Message::Text(t) => Some(t.to_string()),
        Message::Binary(b) => String::from_utf8(b.to_vec()).ok(),
        _ => None,
    }
}

/// Un messaggio d'errore senza la chiave dentro.
fn senza_chiave(testo: &str, chiave: &str) -> String {
    if chiave.is_empty() {
        testo.to_string()
    } else {
        testo.replace(chiave, "***")
    }
}

/// Una conversazione dal vivo e' aperta adesso.
static IN_CORSO: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Se adesso e' aperta una conversazione con Gemini Live: chi vuole parlare
/// mentre c'e' (una consegna di un Dot) scrive e basta.
pub fn in_corso() -> bool {
    IN_CORSO.load(std::sync::atomic::Ordering::SeqCst)
}

/// Tiene acceso [`in_corso`] finche' vive, anche se la conversazione finisce
/// con un errore.
struct Aperta;

impl Aperta {
    fn nuova() -> Self {
        IN_CORSO.store(true, std::sync::atomic::Ordering::SeqCst);
        Aperta
    }
}

impl Drop for Aperta {
    fn drop(&mut self) {
        IN_CORSO.store(false, std::sync::atomic::Ordering::SeqCst);
    }
}

/// Da dove arriva la voce di chi parla, in una conversazione dal vivo
/// (D455).
pub enum Microfono {
    /// Il microfono del PC, per pezzo di nome; senza, il predefinito.
    DelPc(Option<String>),
    /// Il microfono di un dispositivo del portale: i suoi pezzi da 100 ms a
    /// 16 kHz, cosi' come arrivano (`orecchi::Lontano::dal_vivo`), e la sua
    /// bocca (D457): chi parla al dispositivo sente la risposta da li'. Senza
    /// bocca la voce esce dal PC. `senza_eco` (D460): il dispositivo dice che
    /// dal microfono toglie da se' quello che esce dal suo altoparlante
    /// (`orecchi::Lontano::toglie_l_eco`).
    Lontano {
        pezzi: mpsc::Receiver<Vec<i16>>,
        bocca: Option<Arc<dyn Bocca>>,
        senza_eco: bool,
    },
}

/// Il microfono del PC aperto, o il compito che passa i pezzi di un
/// dispositivo: si chiude quando lo si butta.
enum Aperto {
    DelPc(#[allow(dead_code)] nova_voce::dal_vivo::Microfono),
    Lontano(tokio::task::JoinHandle<()>),
}

impl Drop for Aperto {
    fn drop(&mut self) {
        if let Aperto::Lontano(compito) = self {
            compito.abort();
        }
    }
}

/// I campioni di un dispositivo, da interi a virgola.
fn da_pcm16(pcm: &[i16]) -> Vec<f32> {
    pcm.iter().map(|c| *c as f32 / 32768.0).collect()
}

/// Chi parla puo' interrompere NOVA parlandole sopra? Solo se nel pannello
/// c'e' scritto (ha le cuffie) e, quando la voce esce da un dispositivo
/// (D458), solo se il dispositivo toglie da se' l'eco (D460).
///
/// «Interrompibile» vuol dire mandare il microfono anche mentre NOVA parla.
/// Con le cuffie del PC il microfono non la sente. Un tablet ha microfono e
/// altoparlante nello stesso pezzo di plastica: il 29 novembre, alla prima
/// conversazione dal tablet, NOVA ha sentito la sua voce, l'ha presa per
/// qualcuno che le parlava sopra, si e' interrotta e si e' risposta da sola.
/// Da un dispositivo che non toglie l'eco, quindi, non si interrompe. Uno
/// che la toglie (apre microfono e altoparlante in modo «comunicazione», e
/// lo dice in ogni pezzo) manda un microfono dove la voce di NOVA non c'e':
/// li' le si parla sopra, ma non sulla parola: lo decide pezzo per pezzo la
/// [`GuardiaDellEco`], da quello che dal microfono torna davvero.
pub fn si_puo_interrompere(
    nel_pannello: bool,
    la_bocca_e_lontana: bool,
    il_dispositivo_toglie_l_eco: bool,
) -> bool {
    nel_pannello && (!la_bocca_e_lontana || il_dispositivo_toglie_l_eco)
}

/// Sotto questa forza, mentre NOVA parla da un dispositivo, quello che torna
/// dal suo microfono e' l'eco che resta, o la stanza: non qualcuno che le
/// parla sopra. E' l'energia del pezzo cosi' come arriva, prima del guadagno.
/// Sul Tab A8 (30 novembre), col sistema che ha imparato la stanza, di un
/// parlato di prova torna al piu' 0,003; senza, 0,4.
pub const SOGLIA_DELL_ECO: f32 = 0.01;

/// Quanti pezzi di fila, mentre NOVA parla, devono tornare sotto la soglia
/// perche' la guardia creda che l'eco e' tolta: due secondi. Il segnale
/// d'attesa dura meno, e da solo non la convince.
pub const PEZZI_DELLA_PROVA: u32 = 20;

/// La guardia dell'eco di un dispositivo che dice di toglierla (D460).
///
/// Il sistema del dispositivo toglie dal microfono quello che esce
/// dall'altoparlante, ma deve prima imparare la stanza: sul Tab A8, appena
/// aperto, i primi dieci secondi di voce tornano dal microfono dieci volte
/// piu' piano e basta (0,08 invece di 0,25), e solo dopo quasi niente. Dieci
/// secondi di NOVA che si sente sono NOVA che si interrompe da sola (D458).
/// E riparte da capo ogni volta che il dispositivo riapre il microfono.
///
/// Quindi non ci si fida della parola: a ogni conversazione si guarda. La
/// guardia vede ogni pezzo del microfono del dispositivo prima che parta per
/// il server, e dice se passa o se al suo posto va il silenzio.
///
/// - **Finche' non e' provata**, e' come da un dispositivo che l'eco non la
///   toglie: mentre NOVA parla, e per un momento dopo, il microfono tace.
///   Intanto conta: [`PEZZI_DELLA_PROVA`] pezzi di fila sotto la
///   [`SOGLIA_DELL_ECO`] mentre NOVA parla, e l'eco e' provata tolta.
/// - **Provata**, mentre NOVA parla passa solo quello che supera la soglia:
///   qualcuno che le parla sopra. Il resto e' silenzio, perche' il guadagno
///   non gonfi quel poco di eco che resta fino a farlo sembrare una voce.
///
/// Se nella stanza c'e' rumore sopra la soglia la prova non riesce, e a NOVA
/// non si parla sopra: come prima, non peggio.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct GuardiaDellEco {
    provata: bool,
    /// Pezzi di fila sotto la soglia mentre NOVA parla.
    puliti_di_fila: u32,
    /// Da quanti millisecondi la bocca non ha piu' voce da suonare.
    tace_da_ms: u64,
    /// Quanti pezzi con NOVA che parla sono serviti alla prova.
    pezzi_prima_della_prova: u32,
    /// Il pezzo piu' forte fra quelli zittiti dopo la prova: l'eco che resta.
    piu_forte_sotto: f32,
    /// Quanti pezzi sono passati sopra la voce di NOVA dopo la prova.
    passati_sopra: u32,
}

impl GuardiaDellEco {
    /// A conversazione appena aperta: niente e' provato, e NOVA tace da
    /// sempre.
    pub fn nuova() -> Self {
        Self {
            tace_da_ms: u64::MAX,
            ..Self::default()
        }
    }

    /// Un pezzo del microfono del dispositivo: `forza` e' la sua energia
    /// cosi' come arriva, `parla` dice se la bocca del dispositivo ha voce
    /// da suonare. Torna se il pezzo passa; se no, al suo posto va silenzio.
    pub fn guarda(&mut self, forza: f32, parla: bool) -> bool {
        self.tace_da_ms = if parla {
            0
        } else {
            self.tace_da_ms
                .saturating_add(nova_live::MS_PER_PEZZO as u64)
        };
        if self.provata {
            let passa = !parla || forza >= SOGLIA_DELL_ECO;
            if parla && passa {
                self.passati_sopra += 1;
            } else if parla {
                self.piu_forte_sotto = self.piu_forte_sotto.max(forza);
            }
            return passa;
        }
        if parla {
            self.pezzi_prima_della_prova += 1;
            if forza < SOGLIA_DELL_ECO {
                self.puliti_di_fila += 1;
                self.provata = self.puliti_di_fila >= PEZZI_DELLA_PROVA;
            } else {
                self.puliti_di_fila = 0;
            }
        } else {
            // Una pausa spezza la fila: due note d'attesa non sono una voce.
            self.puliti_di_fila = 0;
        }
        nova_live::manda_il_microfono(false, parla, self.tace_da_ms)
    }

    /// L'eco e' provata tolta: da qui a NOVA si puo' parlare sopra.
    pub fn provata(&self) -> bool {
        self.provata
    }
}

/// Quanto e' forte un pezzo del microfono: il valore efficace, da 0 a 1.
fn forza(pezzo: &[f32]) -> f32 {
    if pezzo.is_empty() {
        return 0.0;
    }
    (pezzo.iter().map(|c| c * c).sum::<f32>() / pezzo.len() as f32).sqrt()
}

/// La guardia di una conversazione: la guarda anche chi, alla fine, ne
/// scrive il conto.
type Guardia = Arc<std::sync::Mutex<GuardiaDellEco>>;

/// Passa alla conversazione i pezzi del microfono di un dispositivo, finche'
/// arrivano e qualcuno li vuole. Se c'e' la guardia dell'eco, ogni pezzo
/// passa prima da lei, cosi' com'e' arrivato: quello che non lascia passare
/// diventa silenzio, prima che il guadagno lo tocchi.
async fn passa_i_pezzi(
    mut pezzi: mpsc::Receiver<Vec<i16>>,
    tx: mpsc::Sender<Vec<i16>>,
    mut ingresso: nova_voce::pulizia::Ingresso,
    guardia: Option<Guardia>,
    bocca: Arc<dyn Bocca>,
) {
    while let Some(pezzo) = pezzi.recv().await {
        let mut pezzo = da_pcm16(&pezzo);
        if let Some(guardia) = &guardia {
            let mut g = guardia.lock().unwrap();
            let era_provata = g.provata();
            if !g.guarda(forza(&pezzo), bocca.in_coda_ms() > 0) {
                pezzo.fill(0.0);
            }
            if g.provata() && !era_provata {
                tracing::info!(
                    pezzi = g.pezzi_prima_della_prova,
                    "dal vivo: l'eco e' tolta, a NOVA si puo' parlare sopra"
                );
            }
        }
        let pezzo = ingresso.passa(pezzo, nova_live::guadagno);
        if !pezzo.is_empty() && tx.send(nova_live::in_pcm16(&pezzo)).await.is_err() {
            break;
        }
    }
}

/// La conversazione col microfono e l'altoparlante veri, dopo il risveglio.
pub async fn conversa_davvero(
    server: Arc<crate::server::Server>,
    s: &Scelte,
    da: Microfono,
    primo: Option<String>,
    riprende: bool,
    aperta: &mut bool,
) -> Result<Chiusura> {
    let _aperta = Aperta::nuova();
    let la_bocca_e_lontana = matches!(&da, Microfono::Lontano { bocca: Some(_), .. });
    let senza_eco = matches!(
        &da,
        Microfono::Lontano {
            senza_eco: true,
            ..
        }
    );
    let scelte = Scelte {
        interrompibile: si_puo_interrompere(s.interrompibile, la_bocca_e_lontana, senza_eco),
        ..s.clone()
    };
    let s = &scelte;
    tracing::info!(
        orecchio = if matches!(&da, Microfono::DelPc(_)) {
            "PC"
        } else {
            "dispositivo"
        },
        bocca = if la_bocca_e_lontana {
            "dispositivo"
        } else {
            "PC"
        },
        interrompibile = s.interrompibile,
        eco_tolta = senza_eco,
        "dal vivo: comincia"
    );
    let bocca: Arc<dyn Bocca> = match &da {
        Microfono::Lontano {
            bocca: Some(lontana),
            ..
        } => lontana.clone(),
        _ => Arc::new(
            tokio::task::spawn_blocking(|| {
                nova_voce::dal_vivo::altoparlante(crate::caps_voce::uscita_scelta().as_deref())
            })
                .await
                .map_err(|e| anyhow!("{e}"))??,
        ),
    };
    // Da un dispositivo che dice di togliere l'eco, se a NOVA si puo' parlare
    // sopra lo decide la guardia, pezzo per pezzo.
    let guardia: Option<Guardia> = (s.interrompibile && la_bocca_e_lontana)
        .then(|| Arc::new(std::sync::Mutex::new(GuardiaDellEco::nuova())));
    let (tx, rx) = mpsc::channel::<Vec<i16>>(64);
    let microfono = match da {
        Microfono::DelPc(nome) => {
            // Il microfono si pulisce prima di mandarlo (D446): senza, il
            // rumore della stanza arrivava al server gonfiato dal guadagno, e
            // il server lo prendeva per l'utente che parla.
            let mut ingresso =
                nova_voce::pulizia::Ingresso::nuovo(s.pulisci, nova_live::FREQUENZA_INGRESSO);
            let frequenza = ingresso.frequenza();
            Aperto::DelPc(
                tokio::task::spawn_blocking(move || {
                    nova_voce::dal_vivo::microfono(
                        nome.as_deref(),
                        frequenza,
                        nova_live::MS_PER_PEZZO,
                        move |pezzo| {
                            let pezzo = ingresso.passa(pezzo, nova_live::guadagno);
                            // I primi pezzi aspettano il cancello: non c'e'
                            // ancora niente da mandare.
                            pezzo.is_empty()
                                || tx.blocking_send(nova_live::in_pcm16(&pezzo)).is_ok()
                        },
                    )
                })
                .await
                .map_err(|e| anyhow!("{e}"))??,
            )
        }
        Microfono::Lontano { pezzi, .. } => {
            // I pezzi di un dispositivo arrivano gia' a 16 kHz. Il guadagno
            // e' quello del microfono del PC; la pulizia no: RNNoise lavora a
            // 48 kHz, e su una voce salita da 16 non e' stato provato.
            let ingresso =
                nova_voce::pulizia::Ingresso::nuovo(false, nova_live::FREQUENZA_INGRESSO);
            Aperto::Lontano(tokio::spawn(passa_i_pezzi(
                pezzi,
                tx,
                ingresso,
                guardia.clone(),
                bocca.clone(),
            )))
        }
    };
    let mani: Arc<dyn Mani> = Arc::new(ManiDiNova {
        server: server.clone(),
    });
    let esito = conversa(
        s,
        rx,
        bocca,
        mani,
        server.ctx.bus.clone(),
        primo,
        riprende,
        aperta,
    )
    .await;
    drop(microfono);
    if let Some(guardia) = &guardia {
        let g = guardia.lock().unwrap();
        tracing::info!(
            provata = g.provata,
            pezzi_prima = g.pezzi_prima_della_prova,
            eco_che_resta_per_mille = (g.piu_forte_sotto * 1000.0).round() as u32,
            passati_sopra = g.passati_sopra,
            "dal vivo: la guardia dell'eco"
        );
    }
    if esito.as_ref().is_ok_and(|c| *c == Chiusura::Fine) {
        // Chiudere vuol dire chiudere, come nella conversazione classica:
        // la prossima volta si ricomincia, non si riprende.
        server
            .agente
            .dimentica(crate::agente::SESSIONE_PREDEFINITA)
            .await;
    }
    esito
}

/// La prova di una voce: Gemini Live si presenta con quella voce, e la si
/// sente. Torna quanto ha parlato e cosa ha detto; se l'altoparlante non
/// c'e', lo dice senza fallire.
pub async fn prova_voce(s: &Scelte, voce: &str) -> Result<Value> {
    si_puo(s).map_err(|e| anyhow!(e))?;
    let voce = nova_live::voce_valida(voce);
    let inizio = Instant::now();
    let (ws, _) = tokio::time::timeout(
        ATTESA_APERTURA,
        tokio_tungstenite::connect_async(indirizzo(s)),
    )
    .await
    .map_err(|_| anyhow!("Gemini Live non risponde"))?
    .map_err(|e| {
        anyhow!(
            "Gemini Live non si collega: {}",
            senza_chiave(&e.to_string(), &s.chiave)
        )
    })?;
    let (mut verso, mut da) = ws.split();
    let apertura = Apertura {
        modello: s.modello.clone(),
        voce: voce.to_string(),
        istruzioni: format!(
            "Sei la voce di NOVA. Rispondi in {}, con calore e in una frase sola.",
            nova_live::nome_lingua(&s.lingua)
        ),
        funzioni: json!([]),
        ripresa: None,
        lingua: s.lingua.clone(),
    };
    verso
        .send(Message::Text(
            nova_live::setup(&apertura).to_string().into(),
        ))
        .await?;
    let mut voce_pcm: Vec<i16> = Vec::new();
    let mut detto = String::new();
    let mut primo_ms: Option<u128> = None;
    let mut aperta = false;
    let scadenza = Instant::now() + Duration::from_secs(40);
    loop {
        let resto = scadenza.saturating_duration_since(Instant::now());
        let Ok(m) = tokio::time::timeout(resto, da.next()).await else {
            return Err(anyhow!(
                "Gemini Live non ha finito di parlare entro 40 secondi"
            ));
        };
        let Some(m) = m else {
            return Err(anyhow!("Gemini Live ha chiuso a meta' della prova"));
        };
        let Some(t) = testo_del_messaggio(
            m.map_err(|e| anyhow!("{}", senza_chiave(&e.to_string(), &s.chiave)))?,
        ) else {
            continue;
        };
        let mut finito = false;
        for p in nova_live::leggi(&t) {
            match p {
                DalServer::Pronto if !aperta => {
                    aperta = true;
                    let frase = format!(
                        "Presentati in una frase: sei la voce di NOVA, e ti chiami {voce}."
                    );
                    verso
                        .send(Message::Text(
                            nova_live::ingresso_testo(&frase).to_string().into(),
                        ))
                        .await?;
                }
                DalServer::Voce(pcm) => {
                    primo_ms.get_or_insert(inizio.elapsed().as_millis());
                    voce_pcm.extend(pcm);
                }
                DalServer::Detto(t) => detto.push_str(&t),
                DalServer::TurnoFinito => finito = true,
                DalServer::Errore(e) => return Err(anyhow!("Gemini Live: {e}")),
                _ => {}
            }
        }
        if finito {
            break;
        }
    }
    let _ = verso.close().await;
    let secondi = voce_pcm.len() as f64 / nova_live::FREQUENZA_USCITA as f64;
    // Si suona tutta, e si aspetta che finisca: la prova e' sentirla.
    let suonato = tokio::task::spawn_blocking(move || -> Result<(), String> {
        let a = nova_voce::dal_vivo::altoparlante(crate::caps_voce::uscita_scelta().as_deref())
            .map_err(|e| e.to_string())?;
        Bocca::suona(&a, &voce_pcm);
        let fine = Instant::now() + Duration::from_secs_f64(secondi + 3.0);
        while a.in_coda_ms() > 0 && Instant::now() < fine {
            std::thread::sleep(Duration::from_millis(50));
        }
        std::thread::sleep(Duration::from_millis(150));
        Ok(())
    })
    .await
    .map_err(|e| anyhow!("{e}"))?;
    Ok(json!({
        "voce": voce,
        "secondi": (secondi * 10.0).round() / 10.0,
        "primo_audio_ms": primo_ms,
        "detto": detto.trim(),
        "suonato": suonato.is_ok(),
        "perche_non_suonato": suonato.err(),
    }))
}

/// L'ora e la data del PC, come si dicono: e' la risposta alla funzione
/// `ora_del_pc` del modello vocale (D464). `istante` in secondi dal 1970,
/// `fuso` quanti secondi il PC sta avanti a Greenwich in quell'istante.
fn ora_del_pc(istante: i64, fuso: i64) -> Value {
    const GIORNI: [&str; 7] = [
        "luned\u{ec}",
        "marted\u{ec}",
        "mercoled\u{ec}",
        "gioved\u{ec}",
        "venerd\u{ec}",
        "sabato",
        "domenica",
    ];
    const MESI: [&str; 12] = [
        "gennaio",
        "febbraio",
        "marzo",
        "aprile",
        "maggio",
        "giugno",
        "luglio",
        "agosto",
        "settembre",
        "ottobre",
        "novembre",
        "dicembre",
    ];
    let d = nova_calendario::da_istante(istante, fuso);
    json!({
        "ora": format!("{:02}:{:02}", d.ora, d.minuto),
        "giorno": GIORNI[d.giorno_settimana() as usize % 7],
        "data": format!("{} {} {}", d.giorno, MESI[(d.mese as usize + 11) % 12], d.anno),
    })
}

#[cfg(test)]
mod prove {
    use super::*;

    /// D464: il 21 dicembre 2026 alle 19:29 di Greenwich sul PC di sviluppo
    /// erano le 20:29, e la voce ha detto «le 19:29».
    #[test]
    fn l_ora_del_pc_e_quella_del_suo_fuso_non_quella_di_greenwich() {
        let alle_19_29 =
            nova_calendario::giorni_dal_1970(2026, 12, 21) * 86_400 + 19 * 3600 + 29 * 60;
        let v = ora_del_pc(alle_19_29, 3600);
        assert_eq!(v["ora"], "20:29");
        assert_eq!(v["giorno"], "luned\u{ec}");
        assert_eq!(v["data"], "21 dicembre 2026");
        // A cavallo della mezzanotte cambiano anche il giorno e la data.
        let v = ora_del_pc(alle_19_29 + 4 * 3600, 3600);
        assert_eq!(
            (v["ora"].as_str(), v["giorno"].as_str()),
            (Some("00:29"), Some("marted\u{ec}"))
        );
        assert_eq!(v["data"], "22 dicembre 2026");
        // Senza fuso e' l'ora di Greenwich: quella che si sentiva.
        assert_eq!(ora_del_pc(alle_19_29, 0)["ora"], "19:29");
    }

    fn ambiente_vuoto(_: &str) -> Option<String> {
        None
    }

    #[test]
    fn le_scelte_vengono_dal_pannello_e_la_chiave_dall_ambiente_prima() {
        let cfg = json!({
            "voice": { "conversazione": "gemini_live", "live_api_key": "dal-file",
                       "live_voce": "puck", "live_interrompibile": true },
            "ui": { "lingua": "en" }
        });
        let s = scelte(&cfg, &ambiente_vuoto);
        assert!(s.attiva && s.interrompibile && !s.solo_locale);
        assert_eq!((s.chiave.as_str(), s.voce.as_str()), ("dal-file", "Puck"));
        assert_eq!(s.modello, nova_live::MODELLO_LIVE);
        assert_eq!(s.lingua, "en");
        let dall_ambiente = scelte(&cfg, &|n| {
            (n == "GOOGLE_API_KEY").then(|| "dall-ambiente".into())
        });
        assert_eq!(dall_ambiente.chiave, "dall-ambiente");
        let di_serie = scelte(&json!({}), &ambiente_vuoto);
        assert!(!di_serie.attiva && !di_serie.interrompibile);
        // D458: da un dispositivo che non toglie l'eco non si interrompe,
        // qualunque cosa dica il pannello; dal PC decide il pannello.
        assert!(si_puo_interrompere(true, false, false));
        assert!(!si_puo_interrompere(true, true, false));
        assert!(!si_puo_interrompere(false, false, false));
        assert!(!si_puo_interrompere(false, true, false));
        // D460: da un dispositivo che la toglie decide il pannello, come dal
        // PC; e che il microfono sia pulito non conta se la voce esce dal PC.
        assert!(si_puo_interrompere(true, true, true));
        assert!(!si_puo_interrompere(false, true, true));
        assert!(si_puo_interrompere(true, false, true));
        assert!(!si_puo_interrompere(false, false, true));
        // D446: la pulizia del microfono e' accesa di serie, e si spegne.
        assert!(di_serie.pulisci && s.pulisci);
        let spenta = scelte(
            &json!({ "voice": { "pulizia_microfono": false } }),
            &ambiente_vuoto,
        );
        assert!(!spenta.pulisci);
        assert_eq!(
            (di_serie.voce.as_str(), di_serie.lingua.as_str()),
            (nova_live::VOCE_PREDEFINITA, "it")
        );
    }

    /// La guardia vede una fila di pezzi: per ognuno, se passa.
    fn passano(g: &mut GuardiaDellEco, pezzi: &[(f32, bool)]) -> Vec<bool> {
        pezzi
            .iter()
            .map(|(forza, parla)| g.guarda(*forza, *parla))
            .collect()
    }

    /// D460: finche' l'eco non e' provata tolta, da un dispositivo che dice
    /// di toglierla il microfono tace mentre NOVA parla, come da uno che non
    /// lo dice (D458); e anche chi le parla sopra non passa.
    #[test]
    fn finche_l_eco_non_e_provata_il_microfono_tace_mentre_nova_parla() {
        let mut g = GuardiaDellEco::nuova();
        // Prima che NOVA dica niente passa tutto, anche il silenzio.
        assert_eq!(passano(&mut g, &[(0.0, false), (0.2, false)]), [true, true]);
        // Parla, e torna l'eco di un sistema che non ha ancora imparato la
        // stanza: non passa niente, ne' l'eco ne' chi parla sopra.
        assert_eq!(
            passano(&mut g, &[(0.08, true), (0.001, true), (0.3, true)]),
            [false, false, false]
        );
        assert!(!g.provata());
        // Ha finito: il microfono riparte dopo tre decimi, non prima.
        assert_eq!(
            passano(
                &mut g,
                &[(0.05, false), (0.05, false), (0.05, false), (0.0, false)]
            ),
            [false, false, true, true]
        );
    }

    /// D460: due secondi di fila di voce di NOVA che non torna dal microfono
    /// provano che l'eco e' tolta. Da li' passa chi le parla sopra, e
    /// l'eco che resta diventa silenzio.
    #[test]
    fn due_secondi_di_voce_che_non_torna_provano_che_l_eco_e_tolta() {
        let mut g = GuardiaDellEco::nuova();
        let pulito = (SOGLIA_DELL_ECO / 4.0, true);
        // Diciannove pezzi puliti e poi uno forte: la fila ricomincia.
        let mut pezzi = vec![pulito; PEZZI_DELLA_PROVA as usize - 1];
        pezzi.push((SOGLIA_DELL_ECO, true));
        assert!(passano(&mut g, &pezzi).iter().all(|p| !p));
        assert!(!g.provata());
        // Diciannove, una pausa, e altri diciannove: nemmeno.
        let mut pezzi = vec![pulito; PEZZI_DELLA_PROVA as usize - 1];
        pezzi.push((0.0, false));
        pezzi.extend(vec![pulito; PEZZI_DELLA_PROVA as usize - 1]);
        assert!(passano(&mut g, &pezzi).iter().all(|p| !p));
        assert!(!g.provata());
        // Il ventesimo di fila la prova; lui stesso ancora non passa.
        assert!(!g.guarda(pulito.0, true));
        assert!(g.provata());
        // Da qui, mentre NOVA parla: l'eco che resta tace, chi parla sopra
        // passa, e quando NOVA tace passa tutto da subito.
        assert_eq!(
            passano(
                &mut g,
                &[
                    (0.003, true),
                    (SOGLIA_DELL_ECO, true),
                    (0.2, true),
                    (0.0, true),
                    (0.0, false),
                    (0.004, false),
                ]
            ),
            [false, true, true, false, true, true]
        );
        // E il suo conto: quanti pezzi sono serviti, quanto e' forte l'eco
        // che resta, quanti pezzi sono passati sopra la voce.
        assert_eq!(g.pezzi_prima_della_prova, 3 * PEZZI_DELLA_PROVA - 1);
        assert_eq!((g.piu_forte_sotto, g.passati_sopra), (0.003, 2));
    }

    /// D460: il segnale d'attesa (mezzo secondo di note, D459) non e' una
    /// prova, per quante volte suoni: e' piu' corto di due secondi, e fra
    /// uno e l'altro c'e' silenzio. E una stanza rumorosa non prova mai.
    #[test]
    fn le_note_d_attesa_e_il_rumore_non_provano_niente() {
        let mut g = GuardiaDellEco::nuova();
        for _ in 0..30 {
            // La bocca ha voce per un secondo (le note e il margine del
            // filo), poi tace per sette.
            for _ in 0..10 {
                assert!(!g.guarda(0.0005, true));
            }
            for _ in 0..70 {
                g.guarda(0.0005, false);
            }
        }
        assert!(!g.provata());
        // Una televisione accesa: mentre NOVA parla torna sempre qualcosa.
        for n in 0..600 {
            let forza = if n % 7 == 0 { 0.03 } else { 0.002 };
            assert!(!g.guarda(forza, true));
        }
        assert!(!g.provata());
        // Spenta la televisione, due secondi bastano.
        for _ in 0..PEZZI_DELLA_PROVA {
            g.guarda(0.002, true);
        }
        assert!(g.provata());
    }

    /// Una bocca finta: ha voce da suonare quando glielo si dice.
    struct BoccaFinta(std::sync::atomic::AtomicBool);

    impl Bocca for BoccaFinta {
        fn suona(&self, _pcm: &[i16]) {}
        fn zitta(&self) {}
        fn in_coda_ms(&self) -> u64 {
            if self.0.load(std::sync::atomic::Ordering::SeqCst) {
                700
            } else {
                0
            }
        }
    }

    /// D460: nella conversazione vera i pezzi del dispositivo passano dalla
    /// guardia prima del guadagno. Quello che la guardia ferma arriva al
    /// server come silenzio; quello che lascia passare arriva.
    #[tokio::test]
    async fn i_pezzi_del_dispositivo_passano_dalla_guardia_prima_del_guadagno() {
        use std::sync::atomic::Ordering;
        let forte = vec![3000i16; 1600];
        let piano = vec![30i16; 1600];
        for con_la_guardia in [true, false] {
            let (dal_dispositivo, pezzi) = mpsc::channel::<Vec<i16>>(8);
            let (tx, mut al_server) = mpsc::channel::<Vec<i16>>(8);
            let bocca = Arc::new(BoccaFinta(std::sync::atomic::AtomicBool::new(false)));
            let guardia: Option<Guardia> =
                con_la_guardia.then(|| Arc::new(std::sync::Mutex::new(GuardiaDellEco::nuova())));
            let compito = tokio::spawn(passa_i_pezzi(
                pezzi,
                tx,
                nova_voce::pulizia::Ingresso::nuovo(false, nova_live::FREQUENZA_INGRESSO),
                guardia.clone(),
                bocca.clone(),
            ));
            let arriva = |pezzo: &Vec<i16>, parla: bool| {
                bocca.0.store(parla, Ordering::SeqCst);
                dal_dispositivo.try_send(pezzo.clone()).unwrap();
            };
            // NOVA tace: quello che si dice al dispositivo arriva.
            arriva(&forte, false);
            let arrivato = al_server.recv().await.unwrap();
            assert!(arrivato.iter().all(|c| *c >= 3000), "{:?}", &arrivato[..4]);
            // NOVA parla, e l'eco non e' provata: con la guardia al server
            // arriva silenzio, senza arriverebbe la sua voce.
            arriva(&forte, true);
            let arrivato = al_server.recv().await.unwrap();
            assert_eq!(arrivato.iter().all(|c| *c == 0), con_la_guardia);
            assert_eq!(arrivato.len(), 1600);
            // Due secondi di NOVA che parla senza che torni niente.
            for _ in 0..PEZZI_DELLA_PROVA {
                arriva(&piano, true);
                let arrivato = al_server.recv().await.unwrap();
                assert_eq!(arrivato.iter().all(|c| *c == 0), con_la_guardia);
            }
            if let Some(g) = &guardia {
                assert!(g.lock().unwrap().provata());
            }
            // Provata: chi le parla sopra arriva; l'eco che resta no, e il
            // guadagno non ha niente da gonfiare.
            arriva(&forte, true);
            assert!(al_server.recv().await.unwrap().iter().all(|c| *c >= 3000));
            arriva(&piano, true);
            let arrivato = al_server.recv().await.unwrap();
            assert_eq!(arrivato.iter().all(|c| *c == 0), con_la_guardia);
            // Chiuso il microfono del dispositivo, il compito finisce.
            drop(dal_dispositivo);
            compito.await.unwrap();
            assert!(al_server.recv().await.is_none());
        }
    }

    /// D461: del perche' NOVA non ha risposto nel registro va la prima riga,
    /// accorciata: il fatto, non un racconto.
    #[test]
    fn di_un_errore_di_nova_nel_registro_va_la_prima_riga() {
        let errore = "Antigravity (Google) non ha prodotto output. error: invalid model \
                      selection\nAvailable models:\n  Gemini 4 Hydrogen (High)";
        assert_eq!(
            motivo_per_il_registro(errore),
            "Antigravity (Google) non ha prodotto output. error: invalid model selection"
        );
        assert_eq!(
            motivo_per_il_registro("\n\n  la quota e' finita  \n"),
            "la quota e' finita"
        );
        assert_eq!(motivo_per_il_registro(""), "");
        let lungo = "è".repeat(CARATTERI_DEL_MOTIVO + 50);
        let corto = motivo_per_il_registro(&lungo);
        assert_eq!(corto.chars().count(), CARATTERI_DEL_MOTIVO + 1);
        assert!(corto.ends_with('…'));
        let giusto = "a".repeat(CARATTERI_DEL_MOTIVO);
        assert_eq!(motivo_per_il_registro(&giusto), giusto);
    }

    #[test]
    fn la_forza_di_un_pezzo_e_il_suo_valore_efficace() {
        assert_eq!(forza(&[]), 0.0);
        assert_eq!(forza(&[0.0; 1600]), 0.0);
        assert!((forza(&[0.5, -0.5, 0.5, -0.5]) - 0.5).abs() < 1e-6);
        let tono: Vec<f32> = (0..1600)
            .map(|n| (n as f32 * 440.0 * std::f32::consts::TAU / 16_000.0).sin() * 0.4)
            .collect();
        assert!((forza(&tono) - 0.2828).abs() < 0.001);
    }

    #[test]
    fn senza_chiave_o_con_solo_sul_pc_non_parte() {
        let mut s = scelte(
            &json!({ "voice": { "conversazione": "gemini_live", "live_api_key": "k" } }),
            &ambiente_vuoto,
        );
        assert!(pronta(&s).is_ok());
        s.solo_locale = true;
        assert!(pronta(&s).unwrap_err().contains("solo sul PC"));
        s.solo_locale = false;
        s.chiave.clear();
        assert!(pronta(&s).unwrap_err().contains("chiave"));
        let classica = scelte(
            &json!({ "voice": { "live_api_key": "k" } }),
            &ambiente_vuoto,
        );
        assert!(pronta(&classica).unwrap_err().contains("classica"));
        assert!(
            si_puo(&classica).is_ok(),
            "la prova delle voci si fa anche prima di sceglierla"
        );
    }

    #[test]
    fn la_chiave_non_esce_in_un_errore() {
        assert_eq!(
            senza_chiave("url ...?key=SEGRETA rifiutato", "SEGRETA"),
            "url ...?key=*** rifiutato"
        );
        assert_eq!(senza_chiave("niente", ""), "niente");
    }
}
