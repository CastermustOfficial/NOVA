//! La voce nel canale (D455): il microfono del dispositivo che arriva al PC.
//!
//! Deciso con Gio il 28 novembre: il tablet e' una cosa a cui si parla, e
//! ascoltano tutti e due, il PC e il tablet. Riconoscere la frase di
//! risveglio e' un lavoro del PC (il tablet non ce la fa), quindi il
//! dispositivo manda il suo microfono cosi' com'e': pezzi da un decimo di
//! secondo, mono, a 16 kHz, a 16 bit. Li manda sempre, anche nel silenzio:
//! cosi' il PC ci applica la stessa regola che usa sul suo microfono (il
//! fondo della stanza misurato all'inizio, la soglia sopra il fondo), che e'
//! quella collaudata. Mandare solo quando c'e' suono vorrebbe una regola
//! seconda, sul dispositivo, proprio nel punto dove si rischia di perdere la
//! parola di risveglio: resta un'idea.
//!
//! Un pezzo viaggia come notifica, senza risposta: `voce/pezzo`, coi campioni
//! in base64. Sono 3200 byte ogni decimo di secondo, poco piu' di 4 kB in
//! base64: 256 kbit al secondo di campioni, circa 345 sul filo. Niente si
//! salva: il PC butta tutto quello che non contiene la frase di risveglio,
//! come fa col suo microfono.
//!
//! Qui ci sono la forma del pezzo, che i due capi devono leggere uguale, e
//! [`Pezzi`]: come il microfono del dispositivo diventa pezzi.

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use base64::Engine;
use serde_json::{json, Value};

/// Il metodo con cui il dispositivo manda un pezzo del suo microfono.
pub const METODO_DEL_PEZZO: &str = "voce/pezzo";

/// La frequenza dei campioni che viaggiano: quella che vogliono sia chi
/// trascrive sia la conversazione dal vivo.
pub const FREQUENZA_DEL_MICROFONO: u32 = 16_000;

/// Quanti millisecondi di microfono in un pezzo.
pub const MS_DI_UN_PEZZO: u32 = 100;

/// Il pezzo piu' lungo che il PC accetta: due secondi. Un dispositivo che ne
/// manda di piu' lunghi non e' il nostro programma.
pub const CAMPIONI_IN_UN_PEZZO_AL_PIU: usize = FREQUENZA_DEL_MICROFONO as usize * 2;

/// L'argomento con cui il PC manda al dispositivo un pezzo di voce da
/// suonare (D457). Viaggia con la forma di un evento, ma scritto solo sul
/// filo di quel dispositivo: la voce non passa dal bus, dove la sentirebbe
/// chiunque sia iscritto.
pub const ARGOMENTO_SUONA: &str = "voce.suona";

/// L'argomento con cui il PC dice al dispositivo di tacere subito: chi
/// ascolta ha parlato sopra, e quello che era in coda si butta.
pub const ARGOMENTO_ZITTA: &str = "voce.zitta";

/// La frequenza della voce che viaggia verso il dispositivo: quella che
/// producono i motori vocali del PC e la conversazione dal vivo.
pub const FREQUENZA_DELLA_VOCE: u32 = 24_000;

/// Quanti campioni di voce in un pezzo verso il dispositivo: un quinto di
/// secondo. Una frase intera si manda cosi', a pezzi.
pub const CAMPIONI_DI_VOCE_PER_PEZZO: usize = FREQUENZA_DELLA_VOCE as usize / 5;

/// Il campo con cui il dispositivo dice, in ogni pezzo del suo microfono, che
/// dal microfono toglie da se' quello che esce dal suo altoparlante (D460).
/// Chi non lo dice non lo fa.
pub const CAMPO_DELL_ECO: &str = "eco_tolta";

/// Un pezzo del microfono di un dispositivo che toglie l'eco da se'.
pub fn pezzo_senza_eco(campioni: &[i16]) -> Value {
    let mut p = pezzo(campioni);
    p[CAMPO_DELL_ECO] = json!(true);
    p
}

/// Il dispositivo che ha mandato questo pezzo toglie l'eco da se'?
pub fn toglie_l_eco(params: &Value) -> bool {
    params.get(CAMPO_DELL_ECO).and_then(Value::as_bool) == Some(true)
}

/// Ogni quanto chi tiene un flusso guarda se va chiuso o riaperto.
const OGNI_QUANTO_SI_GUARDA: Duration = Duration::from_millis(100);

/// Quanto si aspetta prima di riaprire un flusso che il sistema ha chiuso:
/// il tempo che il suono finisca di cambiare strada.
pub const PRIMA_DI_RIAPRIRE: Duration = Duration::from_millis(300);

/// Tiene aperto un flusso del suono del dispositivo (il microfono, o
/// l'altoparlante) finche' `ferma` non diventa vero, poi lo butta (D460).
///
/// Il sistema puo' chiuderlo da sotto: su Android succede quando il suono
/// cambia strada, e chi lo aveva aperto resta con un flusso morto in mano,
/// che non dice niente. Chi apre il flusso fa diventare vero `caduto` quando
/// succede; qui quello morto si butta e se ne apre un altro con `riapri`,
/// riprovando finche' non si apre. Blocca: gira nel filo del flusso. Torna
/// quante volte l'ha riaperto.
pub fn tieni_aperto<T>(
    primo: T,
    ferma: &AtomicBool,
    caduto: &AtomicBool,
    mut riapri: impl FnMut() -> Option<T>,
) -> usize {
    let mut flusso = Some(primo);
    let mut riaperto = 0;
    while !ferma.load(Ordering::SeqCst) {
        std::thread::sleep(OGNI_QUANTO_SI_GUARDA);
        if caduto.swap(false, Ordering::SeqCst) {
            // Prima si butta quello morto, poi si apre quello nuovo: due
            // flussi insieme sullo stesso microfono non ci stanno.
            flusso = None;
        }
        if flusso.is_none() {
            std::thread::sleep(PRIMA_DI_RIAPRIRE);
            if ferma.load(Ordering::SeqCst) {
                break;
            }
            flusso = riapri();
            if flusso.is_some() {
                riaperto += 1;
            }
        }
    }
    drop(flusso);
    riaperto
}

/// I parametri di `voce/pezzo` per questi campioni.
pub fn pezzo(campioni: &[i16]) -> Value {
    let mut byte = Vec::with_capacity(campioni.len() * 2);
    for c in campioni {
        byte.extend_from_slice(&c.to_le_bytes());
    }
    json!({ "pcm": base64::engine::general_purpose::STANDARD.encode(byte) })
}

/// I campioni di un `voce/pezzo`, o perche' non si leggono.
pub fn leggi_il_pezzo(params: &Value) -> Result<Vec<i16>, String> {
    let testo = params
        .get("pcm")
        .and_then(Value::as_str)
        .ok_or("nel pezzo mancano i campioni")?;
    // Prima della decodifica: quattro caratteri ogni tre byte.
    if testo.len() > CAMPIONI_IN_UN_PEZZO_AL_PIU * 2 / 3 * 4 + 4 {
        return Err("il pezzo e' troppo lungo".into());
    }
    let byte = base64::engine::general_purpose::STANDARD
        .decode(testo)
        .map_err(|_| "i campioni del pezzo non si leggono")?;
    if byte.len() % 2 != 0 {
        return Err("i campioni del pezzo sono spezzati a meta'".into());
    }
    Ok(byte
        .chunks_exact(2)
        .map(|b| i16::from_le_bytes([b[0], b[1]]))
        .collect())
}

/// Porta dei campioni mono da una frequenza a un'altra mentre arrivano.
///
/// Un'interpolazione lineare che non ricomincia a ogni blocco: fra un
/// blocco e l'altro tiene i campioni non consumati e il punto dov'era
/// arrivata, se no a ogni giuntura ci sarebbe uno scatto. La usano il
/// microfono del dispositivo, verso i 16 kHz del canale, e il suo
/// altoparlante, dai 24 kHz della voce alla frequenza che vuole lui.
pub struct Ricampiona {
    /// Quanti campioni della sorgente per ogni campione che esce.
    passo: f64,
    /// I campioni della sorgente non ancora consumati.
    mono: Vec<f32>,
    /// Dove cade il prossimo campione che esce, dentro `mono`.
    posizione: f64,
}

impl Ricampiona {
    pub fn nuovo(da: u32, a: u32) -> Ricampiona {
        Ricampiona {
            passo: da.max(1) as f64 / a.max(1) as f64,
            mono: Vec::new(),
            posizione: 0.0,
        }
    }

    /// Un blocco della sorgente: aggiunge a `fuori` i campioni che con
    /// questo blocco si possono calcolare.
    pub fn versa(&mut self, blocco: &[f32], fuori: &mut Vec<f32>) {
        self.mono.extend_from_slice(blocco);
        // Ogni campione che esce sta fra due della sorgente: servono tutti e
        // due, quindi l'ultimo della sorgente aspetta il blocco dopo.
        while (self.posizione.floor() as usize) + 1 < self.mono.len() {
            let sotto = self.posizione.floor() as usize;
            let frazione = (self.posizione - sotto as f64) as f32;
            fuori.push(self.mono[sotto] * (1.0 - frazione) + self.mono[sotto + 1] * frazione);
            self.posizione += self.passo;
        }
        let consumati = (self.posizione.floor() as usize).min(self.mono.len());
        self.mono.drain(..consumati);
        self.posizione -= consumati as f64;
    }
}

/// Dal microfono del dispositivo ai pezzi che viaggiano.
///
/// Il microfono consegna quello che vuole lui: 48 kHz o 44,1, uno o due
/// canali, a blocchi di lunghezza qualunque. Qui diventano pezzi da
/// [`MS_DI_UN_PEZZO`] a [`FREQUENZA_DEL_MICROFONO`], mono: i canali si
/// mediano (per capire una voce un microfono stereo non serve) e la
/// frequenza si porta con [`Ricampiona`].
pub struct Pezzi {
    canali: usize,
    ricampiona: Ricampiona,
    /// Un blocco finito a meta' di un quadro: i canali che aspettano gli altri.
    a_meta: Vec<f32>,
    /// I campioni usciti che non fanno ancora un pezzo.
    pronti: Vec<i16>,
}

impl Pezzi {
    /// Per un microfono a `frequenza` hertz e `canali` canali alternati.
    pub fn nuovo(frequenza: u32, canali: usize) -> Pezzi {
        Pezzi {
            canali: canali.max(1),
            ricampiona: Ricampiona::nuovo(frequenza, FREQUENZA_DEL_MICROFONO),
            a_meta: Vec::new(),
            pronti: Vec::new(),
        }
    }

    /// Un blocco del microfono, in virgola fra -1 e 1: tornano i pezzi che
    /// con questo blocco si sono riempiti, anche nessuno.
    pub fn versa(&mut self, blocco: &[f32]) -> Vec<Vec<i16>> {
        self.a_meta.extend_from_slice(blocco);
        let interi = self.a_meta.len() / self.canali * self.canali;
        let mono: Vec<f32> = self.a_meta[..interi]
            .chunks_exact(self.canali)
            .map(|quadro| quadro.iter().sum::<f32>() / self.canali as f32)
            .collect();
        self.a_meta.drain(..interi);
        let mut usciti = Vec::new();
        self.ricampiona.versa(&mono, &mut usciti);
        self.pronti.extend(
            usciti
                .iter()
                .map(|c| (c.clamp(-1.0, 1.0) * 32767.0).round() as i16),
        );

        let lungo = (FREQUENZA_DEL_MICROFONO * MS_DI_UN_PEZZO / 1000) as usize;
        let mut fuori = Vec::new();
        while self.pronti.len() >= lungo {
            fuori.push(self.pronti.drain(..lungo).collect());
        }
        fuori
    }
}

#[cfg(test)]
mod prove {
    use super::*;

    /// Un tono a `hz` hertz, a `frequenza`, su `canali` canali uguali.
    fn tono(hz: f32, frequenza: u32, canali: usize, campioni: usize) -> Vec<f32> {
        let mut v = Vec::with_capacity(campioni * canali);
        for n in 0..campioni {
            let c = (n as f32 * hz * std::f32::consts::TAU / frequenza as f32).sin() * 0.5;
            for _ in 0..canali {
                v.push(c);
            }
        }
        v
    }

    /// Quante volte il segnale passa da sotto a sopra lo zero.
    fn salite(pezzi: &[Vec<i16>]) -> usize {
        let tutti: Vec<i16> = pezzi.concat();
        tutti.windows(2).filter(|w| w[0] < 0 && w[1] >= 0).count()
    }

    #[test]
    fn un_secondo_di_microfono_fa_dieci_pezzi_qualunque_sia_il_microfono() {
        for (frequenza, canali) in [(48_000u32, 2usize), (44_100, 1), (16_000, 1), (8_000, 1)] {
            let mut p = Pezzi::nuovo(frequenza, canali);
            let pezzi = p.versa(&tono(
                200.0,
                frequenza,
                canali,
                frequenza as usize + frequenza as usize / 10,
            ));
            assert!(
                pezzi.len() >= 10,
                "{frequenza} Hz, {canali} canali: {} pezzi",
                pezzi.len()
            );
            assert!(pezzi.iter().all(|x| x.len() == 1600));
            // Il tono e' rimasto un tono a 200 Hz: in un secondo sale 200 volte.
            let salite = salite(&pezzi[..10]);
            assert!(
                (199..=201).contains(&salite),
                "{frequenza} Hz: {salite} salite"
            );
            // E forte com'era: meta' scala.
            let picco = pezzi
                .concat()
                .iter()
                .map(|c| c.unsigned_abs())
                .max()
                .unwrap();
            assert!(
                (15_500..=16_500).contains(&picco),
                "{frequenza} Hz: picco {picco}"
            );
        }
    }

    #[test]
    fn come_arrivano_i_blocchi_non_cambia_quello_che_esce() {
        let sorgente = tono(310.0, 48_000, 2, 48_000);
        let mut intero = Pezzi::nuovo(48_000, 2);
        let tutto_insieme = intero.versa(&sorgente);
        // A blocchi di lunghezze strane, anche dispari: un blocco puo'
        // finire a meta' di un quadro stereo.
        let mut a_pezzi = Pezzi::nuovo(48_000, 2);
        let mut un_po_alla_volta = Vec::new();
        let mut resto = &sorgente[..];
        for lungo in [1usize, 7, 480, 959, 4096, 3, 20_001].iter().cycle() {
            if resto.is_empty() {
                break;
            }
            let n = (*lungo).min(resto.len());
            un_po_alla_volta.extend(a_pezzi.versa(&resto[..n]));
            resto = &resto[n..];
        }
        assert_eq!(tutto_insieme.len(), 10);
        assert_eq!(un_po_alla_volta, tutto_insieme);
    }

    /// D457: la voce verso l'altoparlante del dispositivo, da 24 kHz a
    /// quello che vuole lui, a blocchi come arrivano.
    #[test]
    fn la_voce_si_porta_alla_frequenza_dell_altoparlante_senza_scatti() {
        let voce: Vec<f32> = tono(
            300.0,
            FREQUENZA_DELLA_VOCE,
            1,
            FREQUENZA_DELLA_VOCE as usize,
        );
        for all_altoparlante in [48_000u32, 44_100, 24_000] {
            let mut tutto = Vec::new();
            Ricampiona::nuovo(FREQUENZA_DELLA_VOCE, all_altoparlante).versa(&voce, &mut tutto);
            // Un secondo di voce e' un secondo di altoparlante, meno l'ultimo
            // campione che aspetta il blocco dopo.
            let attesi = all_altoparlante as usize;
            assert!(
                tutto.len() <= attesi && tutto.len() + 3 >= attesi,
                "{all_altoparlante}: {}",
                tutto.len()
            );
            let salite = tutto
                .windows(2)
                .filter(|w| w[0] < 0.0 && w[1] >= 0.0)
                .count();
            assert!(
                (299..=301).contains(&salite),
                "{all_altoparlante} Hz: {salite} salite"
            );
            // A pezzi da un quinto di secondo, come viaggia: esce uguale.
            let mut a_pezzi = Vec::new();
            let mut r = Ricampiona::nuovo(FREQUENZA_DELLA_VOCE, all_altoparlante);
            for pezzo in voce.chunks(CAMPIONI_DI_VOCE_PER_PEZZO) {
                r.versa(pezzo, &mut a_pezzi);
            }
            // Uguale a meno dell'arrotondamento dei conti in virgola: nessuno
            // scatto alle giunture.
            assert!(a_pezzi.len().abs_diff(tutto.len()) <= 1);
            let scarto = a_pezzi
                .iter()
                .zip(&tutto)
                .map(|(a, b)| (a - b).abs())
                .fold(0.0f32, f32::max);
            assert!(scarto < 1e-3, "{all_altoparlante} Hz: scarto {scarto}");
        }
        assert_eq!(CAMPIONI_DI_VOCE_PER_PEZZO, 4800);
        // Un pezzo di voce sta nel pezzo piu' lungo che i due capi accettano.
        assert!(CAMPIONI_DI_VOCE_PER_PEZZO <= CAMPIONI_IN_UN_PEZZO_AL_PIU);
    }

    #[test]
    fn i_canali_si_mediano_e_il_troppo_forte_non_fa_il_giro() {
        // Sinistra a +1, destra a -1: la media e' silenzio.
        let mut p = Pezzi::nuovo(16_000, 2);
        let opposti: Vec<f32> = (0..3200 + 2).flat_map(|_| [1.0f32, -1.0]).collect();
        let pezzi = p.versa(&opposti);
        assert_eq!(pezzi.len(), 2);
        assert!(pezzi.concat().iter().all(|c| *c == 0));
        // Fuori scala: si ferma al massimo, non diventa negativo.
        let mut p = Pezzi::nuovo(16_000, 1);
        let pezzi = p.versa(&vec![3.5f32; 1602]);
        assert!(pezzi[0].iter().all(|c| *c == i16::MAX));
    }

    #[test]
    fn un_pezzo_torna_com_era() {
        let campioni: Vec<i16> = vec![0, 1, -1, 12_345, -12_345, i16::MAX, i16::MIN];
        assert_eq!(leggi_il_pezzo(&pezzo(&campioni)).unwrap(), campioni);
        assert_eq!(leggi_il_pezzo(&pezzo(&[])).unwrap(), Vec::<i16>::new());
    }

    /// D460: chi toglie l'eco lo dice in ogni pezzo; chi tace non lo fa.
    #[test]
    fn il_dispositivo_dice_se_toglie_l_eco() {
        let campioni = [5i16, -5, 300];
        assert!(!toglie_l_eco(&pezzo(&campioni)));
        let senza_eco = pezzo_senza_eco(&campioni);
        assert!(toglie_l_eco(&senza_eco));
        assert_eq!(leggi_il_pezzo(&senza_eco).unwrap(), campioni);
        assert!(!toglie_l_eco(&json!({ "pcm": "", "eco_tolta": "si" })));
        assert!(!toglie_l_eco(&json!({ "pcm": "", "eco_tolta": false })));
        assert!(!toglie_l_eco(&json!({})));
    }

    /// D460: un flusso che il sistema chiude da sotto si riapre, uno alla
    /// volta, riprovando se non si apre; e alla fine non ne resta nessuno.
    #[test]
    fn un_flusso_caduto_si_riapre() {
        use std::sync::atomic::AtomicUsize;
        use std::sync::Arc;

        /// Un flusso finto: conta quanti ce ne sono aperti.
        struct Finto(Arc<AtomicUsize>);
        impl Drop for Finto {
            fn drop(&mut self) {
                self.0.fetch_sub(1, Ordering::SeqCst);
            }
        }
        let aperti = Arc::new(AtomicUsize::new(0));
        let apri = {
            let aperti = aperti.clone();
            move || {
                aperti.fetch_add(1, Ordering::SeqCst);
                Finto(aperti.clone())
            }
        };
        let (ferma, caduto) = (
            Arc::new(AtomicBool::new(false)),
            Arc::new(AtomicBool::new(false)),
        );
        let tentativi = Arc::new(AtomicUsize::new(0));
        let filo = {
            let (ferma, caduto, aperti, tentativi) = (
                ferma.clone(),
                caduto.clone(),
                aperti.clone(),
                tentativi.clone(),
            );
            let primo = apri();
            std::thread::spawn(move || {
                tieni_aperto(primo, &ferma, &caduto, || {
                    assert_eq!(
                        aperti.load(Ordering::SeqCst),
                        0,
                        "quello morto si butta prima di aprirne un altro"
                    );
                    // La seconda caduta non si riapre al primo colpo.
                    (tentativi.fetch_add(1, Ordering::SeqCst) != 1).then(&apri)
                })
            })
        };
        let aspetta = |cosa: &dyn Fn() -> bool| {
            let fine = std::time::Instant::now() + Duration::from_secs(5);
            while !cosa() && std::time::Instant::now() < fine {
                std::thread::sleep(Duration::from_millis(20));
            }
            cosa()
        };
        // Finche' non cade resta quello: nessuno lo riapre per niente.
        std::thread::sleep(Duration::from_millis(350));
        assert_eq!(aperti.load(Ordering::SeqCst), 1);
        assert_eq!(tentativi.load(Ordering::SeqCst), 0);
        // Cade: si riapre, e resta aperto uno solo.
        caduto.store(true, Ordering::SeqCst);
        assert!(aspetta(&|| tentativi.load(Ordering::SeqCst) == 1));
        assert!(aspetta(&|| aperti.load(Ordering::SeqCst) == 1));
        assert!(!caduto.load(Ordering::SeqCst), "la caduta e' stata vista");
        // Cade di nuovo, e la prima volta non si riapre: si riprova.
        caduto.store(true, Ordering::SeqCst);
        assert!(aspetta(&|| tentativi.load(Ordering::SeqCst) == 3));
        assert!(aspetta(&|| aperti.load(Ordering::SeqCst) == 1));
        // Fermato, lo butta, e dice quante volte l'ha riaperto.
        ferma.store(true, Ordering::SeqCst);
        assert_eq!(filo.join().unwrap(), 2);
        assert_eq!(aperti.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn un_decimo_di_secondo_sono_1600_campioni() {
        let quanti = (FREQUENZA_DEL_MICROFONO * MS_DI_UN_PEZZO / 1000) as usize;
        assert_eq!(quanti, 1600);
        let p = pezzo(&vec![7i16; quanti]);
        assert_eq!(leggi_il_pezzo(&p).unwrap().len(), quanti);
        // Poco piu' di 4 kB di testo per pezzo.
        assert_eq!(p["pcm"].as_str().unwrap().len(), 4268);
    }

    #[test]
    fn quello_che_non_e_un_pezzo_si_rifiuta() {
        assert!(leggi_il_pezzo(&json!({})).is_err());
        assert!(leggi_il_pezzo(&json!({ "pcm": 3 })).is_err());
        assert!(leggi_il_pezzo(&json!({ "pcm": "non e' base64!" })).is_err());
        // Tre byte: un campione e mezzo.
        assert!(leggi_il_pezzo(&json!({ "pcm": "AAAA" })).is_err());
    }

    #[test]
    fn un_pezzo_troppo_lungo_si_rifiuta_prima_di_leggerlo() {
        let al_limite = vec![1i16; CAMPIONI_IN_UN_PEZZO_AL_PIU];
        assert_eq!(
            leggi_il_pezzo(&pezzo(&al_limite)).unwrap().len(),
            CAMPIONI_IN_UN_PEZZO_AL_PIU
        );
        let troppo = vec![1i16; CAMPIONI_IN_UN_PEZZO_AL_PIU + 16];
        assert_eq!(
            leggi_il_pezzo(&pezzo(&troppo)).unwrap_err(),
            "il pezzo e' troppo lungo"
        );
    }
}
