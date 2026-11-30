//! Il microfono e l'altoparlante del sistema, aperti (D460).
//!
//! Due modi di aprirli, uno per sistema, con la stessa faccia:
//!
//! - **Su Android** con Oboe, in modo «comunicazione»: e' il modo in cui il
//!   sistema toglie dal microfono quello che esce dall'altoparlante (la
//!   cancellazione dell'eco). E' quello che fanno un telefono in chiamata e
//!   gli assistenti vocali: il 29 novembre Gio ha fatto notare che Gemini
//!   sul telefono, a volume alto, non si sente da solo. Con `cpal` (D455,
//!   D457) si aprivano in modo normale, senza: NOVA sentiva la propria voce,
//!   e il rimedio era non ascoltare mentre parla (D458).
//! - **Altrove** con `cpal`, com'era: serve a costruire e provare il
//!   programma sul PC, dove non c'e' un'eco da togliere.
//!
//! Chi apre riceve un [`Flusso`] da tenere: buttato, il microfono o
//! l'altoparlante si chiude. Il flusso non si sposta fra fili.
//!
//! Il sistema puo' chiudere un flusso da sotto: su Android succede quando il
//! suono cambia strada, e in modo «comunicazione» la cambia da solo appena il
//! microfono parte (visto sul Tab A8 il 30 novembre: riaperto dopo una
//! caduta del filo, il microfono e' durato tre decimi di secondo, e il
//! programma lo credeva aperto). Chi apre da' quindi anche un [`Caduto`]: lo
//! si chiama quando il flusso e' morto, e chi lo teneva lo riapre.

use anyhow::Result;

/// Il microfono consegna cosi': i campioni, la frequenza, quanti canali.
pub type Consegna = Box<dyn FnMut(&[f32], u32, usize) + Send>;

/// L'altoparlante chiede cosi' il prossimo campione, mono.
pub type Prossimo = Box<dyn FnMut() -> f32 + Send>;

/// Chiamato quando il sistema ha chiuso il flusso da sotto: va riaperto.
pub type Caduto = Box<dyn FnMut() + Send>;

#[cfg(target_os = "android")]
mod sistema {
    use super::{Caduto, Consegna, Prossimo};
    use anyhow::{anyhow, Result};
    use oboe::{
        AudioInputCallback, AudioInputStreamSafe, AudioOutputCallback, AudioOutputStreamSafe,
        AudioStream, AudioStreamAsync, AudioStreamBase, AudioStreamBuilder, ContentType,
        DataCallbackResult, Error, Input, InputPreset, Mono, Output, PerformanceMode, SharingMode,
        Usage,
    };

    /// Aperti cosi', il sistema toglie l'eco.
    pub const TOGLIE_L_ECO: bool = true;

    pub struct Ascolta {
        consegna: Consegna,
        caduto: Caduto,
    }

    impl AudioInputCallback for Ascolta {
        type FrameType = (f32, Mono);

        fn on_audio_ready(
            &mut self,
            flusso: &mut dyn AudioInputStreamSafe,
            dati: &[f32],
        ) -> DataCallbackResult {
            (self.consegna)(dati, flusso.get_sample_rate().max(1) as u32, 1);
            DataCallbackResult::Continue
        }

        /// Il sistema ha fermato e chiuso il microfono: di solito il suono
        /// ha cambiato strada.
        fn on_error_after_close(&mut self, _flusso: &mut dyn AudioInputStreamSafe, _errore: Error) {
            (self.caduto)();
        }
    }

    pub struct Suona {
        prossimo: Prossimo,
        caduto: Caduto,
    }

    impl AudioOutputCallback for Suona {
        type FrameType = (f32, Mono);

        fn on_audio_ready(
            &mut self,
            _flusso: &mut dyn AudioOutputStreamSafe,
            dati: &mut [f32],
        ) -> DataCallbackResult {
            for campione in dati.iter_mut() {
                *campione = (self.prossimo)();
            }
            DataCallbackResult::Continue
        }

        fn on_error_after_close(
            &mut self,
            _flusso: &mut dyn AudioOutputStreamSafe,
            _errore: Error,
        ) {
            (self.caduto)();
        }
    }

    pub enum Flusso {
        Ingresso(#[allow(dead_code)] AudioStreamAsync<Input, Ascolta>),
        Uscita(#[allow(dead_code)] AudioStreamAsync<Output, Suona>),
    }

    /// Il microfono, come lo apre una chiamata: la sorgente «comunicazione
    /// vocale» e' quella a cui Android attacca la cancellazione dell'eco. Non
    /// a bassa latenza: sulla via veloce il sistema salta gli effetti.
    pub fn ingresso(consegna: Consegna, caduto: Caduto) -> Result<Flusso> {
        let mut flusso = AudioStreamBuilder::default()
            .set_performance_mode(PerformanceMode::None)
            .set_sharing_mode(SharingMode::Shared)
            .set_input_preset(InputPreset::VoiceCommunication)
            .set_mono()
            .set_f32()
            .set_input()
            .set_callback(Ascolta { consegna, caduto })
            .open_stream()
            .map_err(|e| anyhow!("il microfono non si apre ({e:?}): manca il permesso?"))?;
        flusso
            .start()
            .map_err(|e| anyhow!("il microfono non parte ({e:?})"))?;
        Ok(Flusso::Ingresso(flusso))
    }

    /// L'altoparlante, come lo usa una chiamata: e' la voce che il sistema
    /// sa di dover togliere dal microfono.
    pub fn uscita(prossimo: Prossimo, caduto: Caduto) -> Result<(Flusso, u32)> {
        let mut flusso = AudioStreamBuilder::default()
            .set_performance_mode(PerformanceMode::None)
            .set_sharing_mode(SharingMode::Shared)
            .set_usage(Usage::VoiceCommunication)
            .set_content_type(ContentType::Speech)
            .set_mono()
            .set_f32()
            .set_output()
            .set_callback(Suona { prossimo, caduto })
            .open_stream()
            .map_err(|e| anyhow!("l'altoparlante non si apre ({e:?})"))?;
        let frequenza = flusso.get_sample_rate().max(1) as u32;
        flusso
            .start()
            .map_err(|e| anyhow!("l'altoparlante non parte ({e:?})"))?;
        Ok((Flusso::Uscita(flusso), frequenza))
    }
}

#[cfg(not(target_os = "android"))]
mod sistema {
    use super::{Caduto, Consegna, Prossimo};
    use anyhow::{anyhow, Context, Result};
    use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};

    /// Sul PC si aprono in modo normale: l'eco non la toglie nessuno.
    pub const TOGLIE_L_ECO: bool = false;

    pub struct Flusso(#[allow(dead_code)] cpal::Stream);

    /// Il flusso e' caduto solo se il pezzo non c'e' piu' (staccato): gli
    /// altri errori passano da soli.
    fn se_e_caduto(mut caduto: Caduto) -> impl FnMut(cpal::StreamError) + Send + 'static {
        move |errore| {
            if matches!(errore, cpal::StreamError::DeviceNotAvailable) {
                caduto();
            }
        }
    }

    pub fn ingresso(mut consegna: Consegna, caduto: Caduto) -> Result<Flusso> {
        let microfono = cpal::default_host()
            .default_input_device()
            .ok_or_else(|| anyhow!("questo dispositivo non ha un microfono"))?;
        let configurazione = microfono
            .default_input_config()
            .context("il microfono non dice come consegna")?;
        let frequenza = configurazione.sample_rate().0;
        let canali = configurazione.channels() as usize;
        let errore = se_e_caduto(caduto);
        let flusso = match configurazione.sample_format() {
            cpal::SampleFormat::F32 => microfono.build_input_stream(
                &configurazione.into(),
                move |dati: &[f32], _| consegna(dati, frequenza, canali),
                errore,
                None,
            ),
            cpal::SampleFormat::I16 => microfono.build_input_stream(
                &configurazione.into(),
                move |dati: &[i16], _| {
                    let v: Vec<f32> = dati.iter().map(|c| *c as f32 / 32768.0).collect();
                    consegna(&v, frequenza, canali)
                },
                errore,
                None,
            ),
            altro => return Err(anyhow!("formato del microfono non gestito: {altro:?}")),
        }
        .context("il microfono non si apre: manca il permesso?")?;
        flusso.play().context("il microfono non parte")?;
        Ok(Flusso(flusso))
    }

    pub fn uscita(mut prossimo: Prossimo, caduto: Caduto) -> Result<(Flusso, u32)> {
        let uscita = cpal::default_host()
            .default_output_device()
            .ok_or_else(|| anyhow!("questo dispositivo non ha un altoparlante"))?;
        let configurazione = uscita
            .default_output_config()
            .context("l'altoparlante non dice come suona")?;
        let frequenza = configurazione.sample_rate().0;
        let canali = (configurazione.channels() as usize).max(1);
        let errore = se_e_caduto(caduto);
        // La stessa voce su tutti i canali.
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
        Ok((Flusso(flusso), frequenza))
    }
}

pub use sistema::{Flusso, TOGLIE_L_ECO};

/// Apre il microfono: da qui in poi `consegna` riceve quello che sente. Se
/// il sistema lo chiude da sotto, chiama `caduto`.
pub fn ingresso(consegna: Consegna, caduto: Caduto) -> Result<Flusso> {
    sistema::ingresso(consegna, caduto)
}

/// Apre l'altoparlante, che chiede a `prossimo` ogni campione; torna anche
/// la sua frequenza. Se il sistema lo chiude da sotto, chiama `caduto`.
pub fn uscita(prossimo: Prossimo, caduto: Caduto) -> Result<(Flusso, u32)> {
    sistema::uscita(prossimo, caduto)
}
