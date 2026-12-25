//! The sound of a recording, as the models want it: one channel, 16 000 samples a second.

use ravn_core::engine::Why;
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

/// All of the sound in a file, whatever it is packed in.  A damaged stretch is silence, and a file
/// that is cut off is read as far as it goes.
pub fn read(path: &Path) -> Result<Vec<f32>, Why> {
    let file = File::open(path).map_err(|_| Why::Unreadable)?;
    let mut hint = Hint::new();
    if let Some(e) = path.extension().and_then(|e| e.to_str()) { hint.with_extension(e); }
    let stream = MediaSourceStream::new(Box::new(file), Default::default());
    let mut format = symphonia::default::get_probe().probe(&hint, stream, FormatOptions::default(), MetadataOptions::default()).map_err(|_| Why::UnknownFormat)?;
    let track = format.default_track(TrackType::Audio).ok_or(Why::NoSound)?;
    let id = track.id;
    let params = track.codec_params.as_ref().and_then(|p| p.audio()).ok_or(Why::UnknownFormat)?;
    let mut decoder = codecs().make_audio_decoder(params, &AudioDecoderOptions::default()).map_err(|_| Why::UnknownFormat)?;

    let (mut out, mut mixed, mut all): (Vec<f32>, Vec<f32>, Vec<f32>) = Default::default();
    let mut resampler: Option<(u32, LinearResampler)> = None;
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
        if now as usize == RATE { out.extend_from_slice(&mixed); continue }
        if resampler.as_ref().is_none_or(|r| r.0 != now) { resampler = LinearResampler::create(now as i32, RATE as i32).map(|r| (now, r)) }
        if let Some((_, r)) = &resampler { out.extend(r.resample(&mixed, false)) }
    }
    if let Some((_, r)) = &resampler { out.extend(r.resample(&[], true)) }
    if out.is_empty() { return Err(Why::NoSound) }
    Ok(out)
}
