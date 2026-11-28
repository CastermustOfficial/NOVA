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
//! Il flusso di cpal vive in un filo suo: su Android (come su altri sistemi)
//! un flusso non si sposta fra fili, e chi lo usa non deve saperlo.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::time::Duration;

use anyhow::{anyhow, Context, Result};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use nova_portale::cliente::Collegamento;
use nova_portale::voce::{
    leggi_il_pezzo, pezzo, Pezzi, Ricampiona, FREQUENZA_DELLA_VOCE, METODO_DEL_PEZZO,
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
            let flusso = match flusso(filo, ferma_filo.clone()) {
                Ok(f) => {
                    let _ = pronto_tx.send(Ok(()));
                    f
                }
                Err(e) => {
                    let _ = pronto_tx.send(Err(e));
                    return;
                }
            };
            while !ferma_filo.load(Ordering::SeqCst) {
                std::thread::sleep(Duration::from_millis(100));
            }
            drop(flusso);
        })
        .context("il filo del microfono non parte")?;
    pronto_rx
        .recv_timeout(ATTESA_DEL_MICROFONO)
        .map_err(|_| anyhow!("il microfono non ha risposto entro dieci secondi"))??;
    Ok(Microfono { ferma })
}

/// Il flusso del microfono predefinito, che manda i suoi pezzi sul filo.
fn flusso(filo: Arc<Collegamento>, ferma: Arc<AtomicBool>) -> Result<cpal::Stream> {
    let microfono = cpal::default_host()
        .default_input_device()
        .ok_or_else(|| anyhow!("questo dispositivo non ha un microfono"))?;
    let configurazione = microfono
        .default_input_config()
        .context("il microfono non dice come consegna")?;
    let mut pezzi = Pezzi::nuovo(
        configurazione.sample_rate().0,
        configurazione.channels() as usize,
    );
    // Quando il filo cade i pezzi non partono piu': il microfono si chiude da
    // solo, senza aspettare che qualcuno lo butti.
    let mut manda = move |blocco: &[f32]| {
        for p in pezzi.versa(blocco) {
            if !filo.manda(METODO_DEL_PEZZO, pezzo(&p)) && filo.e_chiuso() {
                ferma.store(true, Ordering::SeqCst);
            }
        }
    };
    let errore = |_e: cpal::StreamError| {};
    let flusso = match configurazione.sample_format() {
        cpal::SampleFormat::F32 => microfono.build_input_stream(
            &configurazione.into(),
            move |dati: &[f32], _| manda(dati),
            errore,
            None,
        ),
        cpal::SampleFormat::I16 => microfono.build_input_stream(
            &configurazione.into(),
            move |dati: &[i16], _| {
                let v: Vec<f32> = dati.iter().map(|c| *c as f32 / 32768.0).collect();
                manda(&v)
            },
            errore,
            None,
        ),
        altro => return Err(anyhow!("formato del microfono non gestito: {altro:?}")),
    }
    .context("il microfono non si apre: manca il permesso?")?;
    flusso.play().context("il microfono non parte")?;
    Ok(flusso)
}

/// L'altoparlante aperto. Si chiude quando lo si butta.
pub struct Altoparlante {
    ferma: Arc<AtomicBool>,
    /// I campioni che aspettano di uscire, alla frequenza dell'altoparlante.
    coda: Arc<Mutex<VecDeque<f32>>>,
    /// Dalla frequenza della voce a quella dell'altoparlante.
    ricampiona: Mutex<Ricampiona>,
    frequenza: u32,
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
    let (pronto_tx, pronto_rx) = mpsc::channel::<Result<u32>>();
    let (ferma_filo, coda_filo) = (ferma.clone(), coda.clone());
    std::thread::Builder::new()
        .name("nova-altoparlante".into())
        .spawn(move || {
            let flusso = match flusso_di_uscita(coda_filo) {
                Ok((f, frequenza)) => {
                    let _ = pronto_tx.send(Ok(frequenza));
                    f
                }
                Err(e) => {
                    let _ = pronto_tx.send(Err(e));
                    return;
                }
            };
            while !ferma_filo.load(Ordering::SeqCst) {
                std::thread::sleep(Duration::from_millis(100));
            }
            drop(flusso);
        })
        .context("il filo dell'altoparlante non parte")?;
    let frequenza = pronto_rx
        .recv_timeout(ATTESA_DEL_MICROFONO)
        .map_err(|_| anyhow!("l'altoparlante non ha risposto entro dieci secondi"))??;
    Ok(Altoparlante {
        ferma,
        coda,
        ricampiona: Mutex::new(Ricampiona::nuovo(FREQUENZA_DELLA_VOCE, frequenza)),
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
        self.ricampiona.lock().unwrap().versa(&voce, &mut pronti);
        self.coda.lock().unwrap().extend(pronti);
    }

    /// Zitto subito (`voce.zitta`): la coda si butta, e la voce che arriva
    /// dopo riparte pulita.
    pub fn zitta(&self) {
        self.coda.lock().unwrap().clear();
        *self.ricampiona.lock().unwrap() = Ricampiona::nuovo(FREQUENZA_DELLA_VOCE, self.frequenza);
    }
}

/// Il flusso dell'altoparlante predefinito, che suona la coda; e la sua
/// frequenza.
fn flusso_di_uscita(coda: Arc<Mutex<VecDeque<f32>>>) -> Result<(cpal::Stream, u32)> {
    let uscita = cpal::default_host()
        .default_output_device()
        .ok_or_else(|| anyhow!("questo dispositivo non ha un altoparlante"))?;
    let configurazione = uscita
        .default_output_config()
        .context("l'altoparlante non dice come suona")?;
    let frequenza = configurazione.sample_rate().0;
    let canali = (configurazione.channels() as usize).max(1);
    // La stessa voce su tutti i canali; finita la coda, silenzio.
    let prossimo = move || coda.lock().unwrap().pop_front().unwrap_or(0.0);
    let errore = |_e: cpal::StreamError| {};
    let flusso = match configurazione.sample_format() {
        cpal::SampleFormat::F32 => uscita.build_output_stream(
            &configurazione.into(),
            move |dati: &mut [f32], _| {
                for quadro in dati.chunks_mut(canali) {
                    quadro.fill(prossimo());
                }
            },
            errore,
            None,
        ),
        cpal::SampleFormat::I16 => uscita.build_output_stream(
            &configurazione.into(),
            move |dati: &mut [i16], _| {
                for quadro in dati.chunks_mut(canali) {
                    quadro.fill((prossimo().clamp(-1.0, 1.0) * 32767.0) as i16);
                }
            },
            errore,
            None,
        ),
        altro => return Err(anyhow!("formato dell'altoparlante non gestito: {altro:?}")),
    }
    .context("l'altoparlante non si apre")?;
    flusso.play().context("l'altoparlante non parte")?;
    Ok((flusso, frequenza))
}
