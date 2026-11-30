//! Il microfono del dispositivo, verso il PC (D455), e il suo altoparlante,
//! dal PC (D457).
//!
//! Il tablet e' una cosa a cui si parla. Riconoscere la frase di risveglio
//! e capire quello che si dice e' lavoro del PC: qui il microfono si apre e
//! basta, e quello che sente parte a pezzi sul filo (`nova_portale::voce`).
//! Si apre quando il filo col PC e' teso e si chiude quando cade: senza PC
//! non c'e' nessuno ad ascoltare, e un microfono aperto per niente e'
//! corrente e basta.
//!
//! L'altoparlante fa il contrario: la voce di NOVA arriva dal PC a pezzi, e
//! qui si suona mentre arriva. Se chi ascolta parla sopra, il PC dice di
//! tacere e quello che era in coda si butta.
//!
//! Come si aprono davvero sta in [`crate::audio`]: su Android in modo
//! «comunicazione», perche' il sistema tolga dal microfono la voce di NOVA
//! (D460). Ogni flusso vive in un filo suo: non si sposta fra fili, e chi lo
//! usa non deve saperlo. Se il sistema lo chiude da sotto, quel filo lo
//! riapre (`nova_portale::voce::tieni_aperto`).

use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::time::Duration;

use crate::audio;
use anyhow::{anyhow, Context, Result};
use nova_portale::cliente::Collegamento;
use nova_portale::voce::{
    leggi_il_pezzo, pezzo, pezzo_senza_eco, tieni_aperto, Pezzi, Ricampiona, FREQUENZA_DELLA_VOCE,
    METODO_DEL_PEZZO,
};
use serde_json::Value;

/// Il microfono aperto. Si chiude quando lo si butta.
pub struct Microfono {
    ferma: Arc<AtomicBool>,
}

impl Drop for Microfono {
    fn drop(&mut self) {
        self.ferma.store(true, Ordering::SeqCst);
    }
}

/// Entro quanto il microfono deve dire se si e' aperto.
const ATTESA_DEL_MICROFONO: Duration = Duration::from_secs(10);

/// Apre il microfono del dispositivo e manda al PC quello che sente, finche'
/// il [`Microfono`] non si butta o il filo non cade. Se non si apre dice
/// perche': di solito manca il permesso.
pub fn apri(filo: Arc<Collegamento>) -> Result<Microfono> {
    let ferma = Arc::new(AtomicBool::new(false));
    let (pronto_tx, pronto_rx) = mpsc::channel::<Result<()>>();
    let ferma_filo = ferma.clone();
    std::thread::Builder::new()
        .name("nova-microfono".into())
        .spawn(move || {
            let caduto = Arc::new(AtomicBool::new(false));
            let apri = || flusso(filo.clone(), ferma_filo.clone(), caduto.clone());
            let primo = match apri() {
                Ok(f) => {
                    let _ = pronto_tx.send(Ok(()));
                    f
                }
                Err(e) => {
                    let _ = pronto_tx.send(Err(e));
                    return;
                }
            };
            tieni_aperto(primo, &ferma_filo, &caduto, || apri().ok());
        })
        .context("il filo del microfono non parte")?;
    pronto_rx
        .recv_timeout(ATTESA_DEL_MICROFONO)
        .map_err(|_| anyhow!("il microfono non ha risposto entro dieci secondi"))??;
    Ok(Microfono { ferma })
}

/// Il flusso del microfono, che manda i suoi pezzi sul filo. Se il sistema
/// toglie l'eco (`audio::TOGLIE_L_ECO`), ogni pezzo lo dice al PC. Se il
/// sistema lo chiude da sotto, `caduto` diventa vero.
fn flusso(
    filo: Arc<Collegamento>,
    ferma: Arc<AtomicBool>,
    caduto: Arc<AtomicBool>,
) -> Result<audio::Flusso> {
    let mut pezzi: Option<Pezzi> = None;
    // Quando il filo cade i pezzi non partono piu': il microfono si chiude da
    // solo, senza aspettare che qualcuno lo butti.
    audio::ingresso(
        Box::new(move |blocco, frequenza, canali| {
            let pezzi = pezzi.get_or_insert_with(|| Pezzi::nuovo(frequenza, canali));
            for p in pezzi.versa(blocco) {
                let da_mandare = if audio::TOGLIE_L_ECO {
                    pezzo_senza_eco(&p)
                } else {
                    pezzo(&p)
                };
                if !filo.manda(METODO_DEL_PEZZO, da_mandare) && filo.e_chiuso() {
                    ferma.store(true, Ordering::SeqCst);
                }
            }
        }),
        Box::new(move || caduto.store(true, Ordering::SeqCst)),
    )
}

/// L'altoparlante aperto. Si chiude quando lo si butta.
pub struct Altoparlante {
    ferma: Arc<AtomicBool>,
    /// I campioni che aspettano di uscire, alla frequenza dell'altoparlante.
    coda: Arc<Mutex<VecDeque<f32>>>,
    /// Dalla frequenza della voce a quella dell'altoparlante, e per quale
    /// frequenza dell'altoparlante e' fatto.
    ricampiona: Mutex<(u32, Ricampiona)>,
    /// La frequenza dell'altoparlante: riaperto dopo una caduta, puo' essere
    /// un'altra.
    frequenza: Arc<AtomicU32>,
}

impl Drop for Altoparlante {
    fn drop(&mut self) {
        self.ferma.store(true, Ordering::SeqCst);
    }
}

/// Apre l'altoparlante del dispositivo. Se non si apre dice perche'.
pub fn altoparlante() -> Result<Altoparlante> {
    let ferma = Arc::new(AtomicBool::new(false));
    let coda: Arc<Mutex<VecDeque<f32>>> = Arc::new(Mutex::new(VecDeque::new()));
    let frequenza = Arc::new(AtomicU32::new(0));
    let (pronto_tx, pronto_rx) = mpsc::channel::<Result<u32>>();
    let (ferma_filo, coda_filo, frequenza_filo) = (ferma.clone(), coda.clone(), frequenza.clone());
    std::thread::Builder::new()
        .name("nova-altoparlante".into())
        .spawn(move || {
            let caduto = Arc::new(AtomicBool::new(false));
            let apri = || flusso_di_uscita(coda_filo.clone(), caduto.clone());
            let primo = match apri() {
                Ok((f, frequenza)) => {
                    frequenza_filo.store(frequenza, Ordering::SeqCst);
                    let _ = pronto_tx.send(Ok(frequenza));
                    f
                }
                Err(e) => {
                    let _ = pronto_tx.send(Err(e));
                    return;
                }
            };
            tieni_aperto(primo, &ferma_filo, &caduto, || {
                let (f, frequenza) = apri().ok()?;
                frequenza_filo.store(frequenza, Ordering::SeqCst);
                Some(f)
            });
        })
        .context("il filo dell'altoparlante non parte")?;
    let all_apertura = pronto_rx
        .recv_timeout(ATTESA_DEL_MICROFONO)
        .map_err(|_| anyhow!("l'altoparlante non ha risposto entro dieci secondi"))??;
    Ok(Altoparlante {
        ferma,
        coda,
        ricampiona: Mutex::new((
            all_apertura,
            Ricampiona::nuovo(FREQUENZA_DELLA_VOCE, all_apertura),
        )),
        frequenza,
    })
}

impl Altoparlante {
    /// Un pezzo di voce arrivato dal PC (`voce.suona`): si accoda a quello
    /// che sta suonando. Un pezzo che non si legge si butta.
    pub fn suona(&self, dati: &Value) {
        let Ok(pcm) = leggi_il_pezzo(dati) else {
            return;
        };
        let voce: Vec<f32> = pcm.iter().map(|c| *c as f32 / 32768.0).collect();
        let mut pronti = Vec::new();
        {
            let frequenza = self.frequenza.load(Ordering::SeqCst);
            let mut ricampiona = self.ricampiona.lock().unwrap();
            if ricampiona.0 != frequenza {
                // L'altoparlante e' stato riaperto a un'altra frequenza.
                *ricampiona = (
                    frequenza,
                    Ricampiona::nuovo(FREQUENZA_DELLA_VOCE, frequenza),
                );
            }
            ricampiona.1.versa(&voce, &mut pronti);
        }
        self.coda.lock().unwrap().extend(pronti);
    }

    /// Zitto subito (`voce.zitta`): la coda si butta, e la voce che arriva
    /// dopo riparte pulita.
    pub fn zitta(&self) {
        self.coda.lock().unwrap().clear();
        let frequenza = self.frequenza.load(Ordering::SeqCst);
        *self.ricampiona.lock().unwrap() = (
            frequenza,
            Ricampiona::nuovo(FREQUENZA_DELLA_VOCE, frequenza),
        );
    }
}

/// Il flusso dell'altoparlante, che suona la coda; e la sua frequenza.
/// Finita la coda, silenzio. Se il sistema lo chiude da sotto, `caduto`
/// diventa vero.
fn flusso_di_uscita(
    coda: Arc<Mutex<VecDeque<f32>>>,
    caduto: Arc<AtomicBool>,
) -> Result<(audio::Flusso, u32)> {
    audio::uscita(
        Box::new(move || coda.lock().unwrap().pop_front().unwrap_or(0.0)),
        Box::new(move || caduto.store(true, Ordering::SeqCst)),
    )
}
