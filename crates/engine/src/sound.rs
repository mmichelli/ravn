//! The sound of a recording, as the models want it: one channel, 16 000 samples a second.

use ravn_core::{engine::Why, waves::{letter, A_SECOND}};
use sherpa_onnx::LinearResampler;
use std::{fs::File, path::Path, sync::OnceLock};
use symphonia::core::{codecs::{audio::AudioDecoderOptions, registry::CodecRegistry}, errors::Error, formats::{probe::Hint, FormatOptions, TrackType}, io::MediaSourceStream, meta::MetadataOptions};

pub const RATE: usize = 16_000;

fn codecs() -> &'static CodecRegistry {
    static ALL: OnceLock<CodecRegistry> = OnceLock::new();
    ALL.get_or_init(|| {
        let mut all = CodecRegistry::new();
        symphonia::default::register_enabled_codecs(&mut all);
        all.register_audio_decoder::<symphonia_adapter_libopus::OpusDecoder>();
        all
    })
}

/// All of the sound in a file, as the models want it.
pub fn read(path: &Path) -> Result<Vec<f32>, Why> {
    let mut out = Vec::new();
    all(path, |sound| out.extend_from_slice(sound))?;
    if out.is_empty() { return Err(Why::NoSound) }
    Ok(out)
}

/// Only these stretches of a recording, in seconds and in order, one after the other.
pub fn stretches(path: &Path, which: &[(f64, f64)]) -> Result<Vec<f32>, Why> {
    let (mut out, mut at) = (Vec::new(), 0);
    all(path, |sound| {
        for &(from, to) in which {
            let place = |t: f64| ((t.max(0.0) * RATE as f64) as usize).clamp(at, at + sound.len()) - at;
            if place(from) < place(to) { out.extend_from_slice(&sound[place(from)..place(to)]) }
        }
        at += sound.len();
    })?;
    if out.is_empty() { return Err(Why::NoSound) }
    Ok(out)
}

/// The whole recording at our rate, a little at a time.
fn all(path: &Path, mut take: impl FnMut(&[f32])) -> Result<(), Why> {
    let mut resampler: Option<(u32, LinearResampler)> = None;
    each(path, |sound, rate| {
        if rate as usize == RATE { return take(sound) }
        if resampler.as_ref().is_none_or(|r| r.0 != rate) { resampler = LinearResampler::create(rate as i32, RATE as i32).map(|r| (rate, r)) }
        if let Some((_, r)) = &resampler { take(&r.resample(sound, false)) }
    })?;
    if let Some((_, r)) = &resampler { take(&r.resample(&[], true)) }
    Ok(())
}

/// The outline of the sound in a file, said a minute at a time: from which letter, and the letters.
pub fn waves(path: &Path, mut say: impl FnMut(usize, String)) -> Result<(), Why> {
    let (mut said, mut letters, mut loudest, mut time) = (0, String::new(), 0_f32, 0.0_f64);
    each(path, |sound, rate| for s in sound {
        loudest = loudest.max(s.abs());
        time += 1.0 / rate as f64;
        if time * A_SECOND as f64 >= (said + letters.len() + 1) as f64 {
            letters.push(letter(std::mem::take(&mut loudest)));
            if letters.len() == A_SECOND * 60 { let n = letters.len(); say(said, std::mem::take(&mut letters)); said += n }
        }
    })?;
    if !letters.is_empty() { say(said, letters) }
    Ok(())
}

/// The sound in a file as one channel, a little at a time with its samples a second, whatever it is
/// packed in.  A damaged stretch is silence, and a file that is cut off is read as far as it goes.
fn each(path: &Path, mut take: impl FnMut(&[f32], u32)) -> Result<(), Why> {
    let file = File::open(path).map_err(|_| Why::Unreadable)?;
    let mut hint = Hint::new();
    if let Some(e) = path.extension().and_then(|e| e.to_str()) { hint.with_extension(e); }
    let stream = MediaSourceStream::new(Box::new(file), Default::default());
    let mut format = symphonia::default::get_probe().probe(&hint, stream, FormatOptions::default(), MetadataOptions::default()).map_err(|_| Why::UnknownFormat)?;
    let track = format.default_track(TrackType::Audio).ok_or(Why::NoSound)?;
    let id = track.id;
    let params = track.codec_params.as_ref().and_then(|p| p.audio()).ok_or(Why::UnknownFormat)?;
    let mut decoder = codecs().make_audio_decoder(params, &AudioDecoderOptions::default()).map_err(|_| Why::UnknownFormat)?;

    let (mut mixed, mut all): (Vec<f32>, Vec<f32>) = Default::default();
    let (mut last, mut now) = (0, RATE as u32);
    // An error here is the end of a file that was cut off.
    while let Ok(Some(packet)) = format.next_packet() {
        if packet.track_id != id { continue }
        match decoder.decode(&packet) {
            Ok(sound) => {
                now = sound.spec().rate();
                let channels = sound.spec().channels().count().max(1);
                all.resize(sound.samples_interleaved(), 0.0);
                sound.copy_to_slice_interleaved(&mut all);
                mixed.clear();
                mixed.extend(all.chunks_exact(channels).map(|c| c.iter().sum::<f32>() / channels as f32));
                last = mixed.len();
            }
            Err(Error::DecodeError(_)) => { mixed.clear(); mixed.resize(last, 0.0) }
            Err(_) => break,
        }
        take(&mixed, now);
    }
    Ok(())
}
