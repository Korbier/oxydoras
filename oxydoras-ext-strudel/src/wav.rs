//! L'écriture d'un fichier WAV, pour écouter ou exporter un morceau.

use std::io::{self, Write};
use crate::synth::Frame;

/// Écrit du son dans le format WAV : 44 octets d'en-tête, puis les valeurs en entiers de 16 bits, une oreille après l'autre.
///
/// `output` peut être un fichier, ou un `Vec<u8>`. Chaque valeur fait une petite écriture : passe un fichier dans un [`BufWriter`](io::BufWriter).
pub fn write_wav(output: &mut impl Write, frames: &[Frame], sample_rate: u32) -> io::Result<()> {
    const CHANNELS: u16 = 2;
    const BYTES_PER_FRAME: u16 = CHANNELS * 2;

    // Les tailles du format sont en 32 bits, soit plus de six heures de son.
    let size = u32::try_from(frames.len() * usize::from(BYTES_PER_FRAME)).ok().and_then(|size| Some((size, size.checked_add(36)?)));
    let Some((data_size, file_size)) = size else {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "morceau trop long pour un fichier WAV"));
    };

    output.write_all(b"RIFF")?;
    output.write_all(&file_size.to_le_bytes())?;
    output.write_all(b"WAVEfmt ")?;
    output.write_all(&16u32.to_le_bytes())?; // la taille de ce qui décrit le format
    output.write_all(&1u16.to_le_bytes())?; // des valeurs brutes, sans compression
    output.write_all(&CHANNELS.to_le_bytes())?;
    output.write_all(&sample_rate.to_le_bytes())?;
    output.write_all(&(sample_rate * u32::from(BYTES_PER_FRAME)).to_le_bytes())?;
    output.write_all(&BYTES_PER_FRAME.to_le_bytes())?;
    output.write_all(&16u16.to_le_bytes())?; // bits par valeur
    output.write_all(b"data")?;
    output.write_all(&data_size.to_le_bytes())?;

    for frame in frames {
        for sample in [frame.left, frame.right] {
            // `as` ramène aux limites ce qui dépasse.
            output.write_all(&((sample * f32::from(i16::MAX)).round() as i16).to_le_bytes())?;
        }
    }
    Ok(())
}
