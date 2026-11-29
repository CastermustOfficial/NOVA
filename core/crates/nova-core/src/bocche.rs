//! Le bocche lontane (D457): l'altoparlante di un dispositivo del portale.
//!
//! Col D455 il tablet ha un orecchio; qui ha la bocca. Quando la
//! conversazione e' del tablet, la voce di NOVA esce dal tablet: se no chi
//! l'ha chiamata da un'altra stanza non sente la risposta, che usciva dal PC.
//!
//! La voce viaggia a pezzi da un quinto di secondo, a 24 kHz
//! (`nova_portale::voce`), con la forma di un evento ma scritta solo sul
//! filo di quel dispositivo: sul bus la sentirebbe chiunque sia iscritto. La
//! bocca nasce con l'orecchio, sullo stesso collegamento, e muore con lui.
//!
//! Quanto resta da suonare il PC non lo vede: lo stima. Sa quanta voce ha
//! mandato e quando; il dispositivo la suona al ritmo del tempo. Serve alla
//! conversazione dal vivo, che mentre NOVA parla non manda il microfono (se
//! no NOVA si sente da sola), e a chi parla una frase intera, per sapere
//! quando ha finito.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use nova_portale::voce::{
    pezzo, ARGOMENTO_SUONA, ARGOMENTO_ZITTA, CAMPIONI_DI_VOCE_PER_PEZZO, FREQUENZA_DELLA_VOCE,
};
use nova_proto::Response;
use serde_json::{json, Value};
use tokio::sync::mpsc;

/// Quanto ci mette un pezzo ad arrivare al dispositivo, a uscire
/// dall'altoparlante e a spegnersi nella stanza: si aggiunge a quello che
/// resta da suonare, perche' il microfono non riparta mentre l'ultima parola
/// e' ancora in aria. Misurato sul Tab A8 il 29 novembre (D458): una nota
/// mandata dal PC torna al PC, dal microfono dello stesso tablet, dopo 0,37
/// secondi. Mezzo secondo, col margine.
pub const RITARDO_DEL_FILO: Duration = Duration::from_millis(500);

/// La bocca di un dispositivo.
pub struct Lontana {
    pub id: String,
    pub nome: String,
    /// Il filo verso il dispositivo: le righe che il suo collegamento scrive.
    /// Vuoto quando il dispositivo se n'e' andato.
    verso: Mutex<Option<mpsc::Sender<String>>>,
    /// Quando finira' di suonare quello che gli e' stato mandato finora.
    fine: Mutex<Option<Instant>>,
}

fn registro() -> &'static Mutex<HashMap<String, Arc<Lontana>>> {
    static R: OnceLock<Mutex<HashMap<String, Arc<Lontana>>>> = OnceLock::new();
    R.get_or_init(|| Mutex::new(HashMap::new()))
}

/// La riga con cui un argomento viaggia verso il dispositivo.
fn riga(argomento: &str, dati: Value) -> String {
    let notifica = Response::notification("event", json!({ "topic": argomento, "data": dati }));
    serde_json::to_string(&notifica).unwrap_or_default()
}

/// Il dispositivo `id` ha una bocca: le righe scritte su `verso` gli
/// arrivano. Se ne aveva gia' una (si e' ricollegato) questa la sostituisce.
pub fn apri(id: &str, nome: &str, verso: mpsc::Sender<String>) -> Arc<Lontana> {
    let bocca = Arc::new(Lontana {
        id: id.to_string(),
        nome: nome.to_string(),
        verso: Mutex::new(Some(verso)),
        fine: Mutex::new(None),
    });
    if let Some(vecchia) = registro()
        .lock()
        .unwrap()
        .insert(id.to_string(), bocca.clone())
    {
        vecchia.verso.lock().unwrap().take();
    }
    bocca
}

/// Il collegamento di questa bocca e' finito. Lascia andare il filo anche se
/// qualcuno tiene ancora la bocca in mano (una conversazione che sta
/// chiudendo): se no il collegamento non finirebbe mai di chiudersi.
pub fn chiudi(bocca: &Arc<Lontana>) {
    bocca.verso.lock().unwrap().take();
    let mut r = registro().lock().unwrap();
    if r.get(&bocca.id).is_some_and(|b| Arc::ptr_eq(b, bocca)) {
        r.remove(&bocca.id);
    }
}

/// La bocca del dispositivo `id`, se e' collegato e ne ha una.
pub fn di(id: &str) -> Option<Arc<Lontana>> {
    registro().lock().unwrap().get(id).cloned()
}

impl Lontana {
    /// Il dispositivo c'e' ancora.
    pub fn aperta(&self) -> bool {
        self.verso
            .lock()
            .unwrap()
            .as_ref()
            .is_some_and(|v| !v.is_closed())
    }

    fn mandata(&self, campioni: usize, ora: Instant) {
        let durata = Duration::from_secs_f64(campioni as f64 / FREQUENZA_DELLA_VOCE as f64);
        let mut fine = self.fine.lock().unwrap();
        // Se stava ancora suonando, questa voce si accoda; se no parte adesso.
        *fine = Some(fine.filter(|f| *f > ora).unwrap_or(ora) + durata);
    }

    /// Un pezzo di voce a 24 kHz, subito e senza aspettare: se il filo e'
    /// indietro il pezzo si perde, che per una voce dal vivo e' meglio che
    /// arrivare tardi.
    pub fn suona(&self, pcm: &[i16]) {
        let Some(verso) = self.verso.lock().unwrap().clone() else {
            return;
        };
        for parte in pcm.chunks(CAMPIONI_DI_VOCE_PER_PEZZO) {
            if verso.try_send(riga(ARGOMENTO_SUONA, pezzo(parte))).is_ok() {
                self.mandata(parte.len(), Instant::now());
            }
        }
    }

    /// Una frase intera, in virgola a 24 kHz: la manda tutta, aspettando il
    /// filo se serve, e torna quanto dura. Se il dispositivo se n'e' andato
    /// dice che non l'ha mandata.
    pub async fn suona_tutto(&self, campioni: &[f32]) -> Result<Duration, String> {
        let Some(verso) = self.verso.lock().unwrap().clone() else {
            return Err(format!("{} non e' piu' collegato", self.nome));
        };
        for parte in campioni.chunks(CAMPIONI_DI_VOCE_PER_PEZZO) {
            let pcm = nova_live::in_pcm16(parte);
            verso
                .send(riga(ARGOMENTO_SUONA, pezzo(&pcm)))
                .await
                .map_err(|_| format!("{} non e' piu' collegato", self.nome))?;
            self.mandata(parte.len(), Instant::now());
        }
        Ok(Duration::from_secs_f64(
            campioni.len() as f64 / FREQUENZA_DELLA_VOCE as f64,
        ))
    }

    /// Zitta subito: chi ascolta ha parlato sopra.
    pub fn zitta(&self) {
        *self.fine.lock().unwrap() = None;
        if let Some(verso) = self.verso.lock().unwrap().as_ref() {
            let _ = verso.try_send(riga(ARGOMENTO_ZITTA, json!({})));
        }
    }

    /// Quanta voce resta da suonare, stimata, col ritardo del filo.
    pub fn in_coda_ms(&self) -> u64 {
        self.in_coda_alle(Instant::now())
    }

    fn in_coda_alle(&self, ora: Instant) -> u64 {
        match *self.fine.lock().unwrap() {
            Some(fine) if fine + RITARDO_DEL_FILO > ora => {
                (fine + RITARDO_DEL_FILO - ora).as_millis() as u64
            }
            _ => 0,
        }
    }
}

impl crate::live::Bocca for Lontana {
    fn suona(&self, pcm: &[i16]) {
        Lontana::suona(self, pcm);
    }
    fn zitta(&self) {
        Lontana::zitta(self);
    }
    fn in_coda_ms(&self) -> u64 {
        Lontana::in_coda_ms(self)
    }
}

#[cfg(test)]
mod prove {
    use super::*;
    use nova_portale::voce::leggi_il_pezzo;

    /// Quello che una riga dice al dispositivo: l'argomento e i campioni.
    fn letta(riga: &str) -> (String, Vec<i16>) {
        let v: Value = serde_json::from_str(riga).unwrap();
        assert_eq!(v["method"], "event");
        assert!(v.get("id").is_none(), "e' una notifica");
        let dati = &v["params"]["data"];
        let campioni = if dati.get("pcm").is_some() {
            leggi_il_pezzo(dati).unwrap()
        } else {
            Vec::new()
        };
        (v["params"]["topic"].as_str().unwrap().to_string(), campioni)
    }

    #[tokio::test]
    async fn la_voce_arriva_al_dispositivo_a_pezzi_da_un_quinto_di_secondo() {
        let (tx, mut rx) = mpsc::channel(64);
        let bocca = apri("prova-pezzi", "Tab A8", tx);
        assert!(bocca.aperta());
        assert!(Arc::ptr_eq(&di("prova-pezzi").unwrap(), &bocca));
        // Mezzo secondo e un po': due pezzi interi e un avanzo.
        let voce: Vec<i16> = (0..12_000 + 700).map(|n| (n % 3000) as i16).collect();
        bocca.suona(&voce);
        let mut arrivati = Vec::new();
        for attesi in [4800usize, 4800, 3100] {
            let (argomento, campioni) = letta(&rx.recv().await.unwrap());
            assert_eq!(argomento, "voce.suona");
            assert_eq!(campioni.len(), attesi);
            arrivati.extend(campioni);
        }
        assert_eq!(arrivati, voce, "tutta, e in ordine");
        assert!(rx.try_recv().is_err());
        chiudi(&bocca);
    }

    #[tokio::test]
    async fn una_frase_intera_si_manda_tutta_anche_se_il_filo_e_stretto() {
        // Un filo dove sta una riga sola: `suona` ne perderebbe, `suona_tutto` aspetta.
        let (tx, mut rx) = mpsc::channel(1);
        let bocca = apri("prova-frase-intera", "tablet", tx);
        let frase = vec![0.25f32; 24_000 * 2 + 10];
        let legge = tokio::spawn(async move {
            let mut campioni = 0usize;
            while let Some(riga) = rx.recv().await {
                let (argomento, c) = letta(&riga);
                assert_eq!(argomento, "voce.suona");
                assert!(c.iter().all(|x| *x == 8192), "0,25 a 16 bit");
                campioni += c.len();
            }
            campioni
        });
        let durata = bocca.suona_tutto(&frase).await.unwrap();
        assert!((durata.as_secs_f64() - 2.0).abs() < 0.01, "{durata:?}");
        // Resta da suonare circa quanto dura, piu' il ritardo del filo.
        let coda = bocca.in_coda_ms();
        assert!((1700..=2600).contains(&coda), "in coda {coda} ms");
        chiudi(&bocca);
        assert_eq!(legge.await.unwrap(), frase.len());
        // Chiusa, non manda piu' e lo dice.
        assert!(!bocca.aperta());
        assert!(bocca.suona_tutto(&frase).await.is_err());
        assert!(di("prova-frase-intera").is_none());
    }

    /// Tutto quello che parla sul PC produce voce alla frequenza a cui
    /// viaggia: i due motori vocali e la conversazione dal vivo. Se uno
    /// cambiasse, dal dispositivo uscirebbe una voce troppo acuta o troppo
    /// grave.
    #[test]
    fn chi_parla_sul_pc_parla_alla_frequenza_del_filo() {
        assert_eq!(nova_voce::FREQUENZA, FREQUENZA_DELLA_VOCE);
        assert_eq!(nova_voce::elevenlabs::FREQUENZA, FREQUENZA_DELLA_VOCE);
        assert_eq!(nova_live::FREQUENZA_USCITA, FREQUENZA_DELLA_VOCE);
    }

    #[test]
    fn quanto_resta_da_suonare_si_stima_dal_tempo() {
        let (tx, _rx) = mpsc::channel(64);
        let bocca = apri("prova-coda", "tablet", tx);
        let t0 = Instant::now();
        let dopo = |ms: u64| t0 + Duration::from_millis(ms);
        let filo = RITARDO_DEL_FILO.as_millis() as u64;
        assert_eq!(
            bocca.in_coda_alle(t0),
            0,
            "prima di parlare non c'e' niente"
        );
        // Un secondo di voce mandato adesso.
        bocca.mandata(24_000, t0);
        assert_eq!(bocca.in_coda_alle(t0), 1000 + filo);
        assert_eq!(bocca.in_coda_alle(dopo(400)), 600 + filo);
        // Altro mezzo secondo mentre suona: si accoda.
        bocca.mandata(12_000, dopo(400));
        assert_eq!(bocca.in_coda_alle(dopo(400)), 1100 + filo);
        // Finito di suonare, col suo ritardo, non resta niente.
        assert_eq!(bocca.in_coda_alle(dopo(1500 + filo)), 0);
        assert_eq!(bocca.in_coda_alle(dopo(1500 + filo - 1)), 1);
        // Dopo una pausa la voce nuova parte da adesso, non da allora.
        bocca.mandata(24_000, dopo(5000));
        assert_eq!(bocca.in_coda_alle(dopo(5000)), 1000 + filo);
        chiudi(&bocca);
    }

    #[tokio::test]
    async fn zitta_butta_la_coda_e_lo_dice_al_dispositivo() {
        let (tx, mut rx) = mpsc::channel(64);
        let bocca = apri("prova-zitta", "tablet", tx);
        bocca.suona(&[100i16; 4800 * 3]);
        assert!(bocca.in_coda_ms() > 0);
        bocca.zitta();
        assert_eq!(bocca.in_coda_ms(), 0);
        let mut argomenti = Vec::new();
        while let Ok(riga) = rx.try_recv() {
            argomenti.push(letta(&riga).0);
        }
        assert_eq!(
            argomenti,
            ["voce.suona", "voce.suona", "voce.suona", "voce.zitta"]
        );
        chiudi(&bocca);
    }

    #[tokio::test]
    async fn chi_si_ricollega_ha_una_bocca_nuova_e_la_vecchia_tace() {
        let (tx1, mut rx1) = mpsc::channel(8);
        let prima = apri("prova-ricollega", "tablet", tx1);
        let (tx2, mut rx2) = mpsc::channel(8);
        let seconda = apri("prova-ricollega", "tablet", tx2);
        assert!(!prima.aperta() && seconda.aperta());
        prima.suona(&[1i16; 100]);
        seconda.suona(&[1i16; 100]);
        assert!(
            rx1.recv().await.is_none(),
            "il filo vecchio e' lasciato andare"
        );
        assert!(rx2.try_recv().is_ok());
        // Chiudere la vecchia non toglie la nuova.
        chiudi(&prima);
        assert!(Arc::ptr_eq(&di("prova-ricollega").unwrap(), &seconda));
        chiudi(&seconda);
        assert!(di("prova-ricollega").is_none());
    }
}
