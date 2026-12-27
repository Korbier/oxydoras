//! La sortie son du PC, avec cpal. C'est le seul fichier qui parle à Windows.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{ErrorKind, FromSample, I24, SampleFormat, SizedSample, Stream, StreamConfig};
use crate::live::{Engine, Sequencer};
use crate::synth::Frame;

/// Joue tant qu'il existe.
pub(super) struct Device {
    _stream: Stream,
    lost: Arc<AtomicBool>,
}

impl Device {
    /// Ouvre la sortie par défaut de Windows, et y branche le séquenceur.
    pub fn open(sequencer: &mut Sequencer) -> Result<Self, String> {
        let device = cpal::default_host().default_output_device().ok_or("aucune sortie son")?;
        // La fréquence et le format sont ceux de la carte : les imposer échouerait sur certains PC.
        let supported = device.default_output_config().map_err(|error| error.to_string())?;
        let config = supported.config();
        let engine = sequencer.connect(config.sample_rate);

        let lost = Arc::new(AtomicBool::new(false));
        let stream = match supported.sample_format() {
            SampleFormat::F32 => build::<f32>(&device, config, engine, lost.clone()),
            SampleFormat::I16 => build::<i16>(&device, config, engine, lost.clone()),
            SampleFormat::I24 => build::<I24>(&device, config, engine, lost.clone()),
            SampleFormat::I32 => build::<i32>(&device, config, engine, lost.clone()),
            format => return Err(format!("format de son inconnu : {format}")),
        };
        let stream = stream.map_err(|error| error.to_string())?;

        // La file est remplie avant le premier appel de la carte son.
        sequencer.advance();
        stream.play().map_err(|error| error.to_string())?;
        tracing::info!("sortie son : {device}, {} Hz, {} canaux", config.sample_rate, config.channels);
        Ok(Self { _stream: stream, lost })
    }

    /// Le casque est débranché, ou Windows a changé de sortie : il faut en rouvrir une.
    pub fn is_lost(&self) -> bool {
        self.lost.load(Ordering::Relaxed)
    }
}

fn build<T: SizedSample + FromSample<f32>>(device: &cpal::Device, config: StreamConfig, mut engine: Engine, lost: Arc<AtomicBool>) -> Result<Stream, cpal::Error> {
    let channels = usize::from(config.channels);
    let on_error = move |error: cpal::Error| {
        // Ceux-là sont passagers : le son continue.
        if !matches!(error.kind(), ErrorKind::Xrun | ErrorKind::RealtimeDenied | ErrorKind::DeviceChanged) {
            lost.store(true, Ordering::Relaxed);
        }
    };
    device.build_output_stream(config, move |output: &mut [T], _: &_| write(&mut engine, channels, output), on_error, None)
}

/// Range les échantillons comme la carte les attend : ceux de tous les canaux d'un même instant se suivent.
fn write<T: SizedSample + FromSample<f32>>(engine: &mut Engine, channels: usize, output: &mut [T]) {
    // Sur la pile : la taille demandée par la carte n'est pas connue d'avance, et ce thread n'a pas le droit d'allouer.
    let mut frames = [Frame::default(); 256];

    for block in output.chunks_mut(frames.len() * channels) {
        let frames = &mut frames[..block.len() / channels];
        engine.fill(frames);
        for (samples, frame) in block.chunks_exact_mut(channels).zip(frames) {
            match samples {
                [mono] => *mono = T::from_sample((frame.left + frame.right) / 2.0),
                // Les deux premiers canaux sont l'avant gauche et l'avant droit. Les autres enceintes se taisent.
                [left, right, others @ ..] => {
                    *left = T::from_sample(frame.left);
                    *right = T::from_sample(frame.right);
                    others.fill(T::EQUILIBRIUM);
                }
                [] => {}
            }
        }
    }
}
