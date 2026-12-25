//! The sound of a recording, as the models want it: one channel, 16 000 samples a second.

use ravn_core::{engine::Why, waves::{letter, A_SECOND}};
use sherpa_onnx::LinearResampler;
use std::{fs::File, path::Path, sync::{mpsc, OnceLock}, thread};
use symphonia::core::{codecs::{audio::AudioDecoderOptions, registry::CodecRegistry}, errors::Error, formats::{probe::Hint, FormatOptions, FormatReader, TrackType}, io::MediaSourceStream, meta::MetadataOptions};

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

/// Where a part may end: somewhere in the last of it, in seconds, where it is quietest.
const NEAR_THE_END: usize = 30 * RATE;
/// How long it must be quiet there: a tenth of a second is only the stop in a word.
const QUIET: usize = RATE * 2 / 5;

/// Reads a recording a part at a time, so that ten hours take no more memory than one.
pub struct Reader { from: mpsc::Receiver<Result<Vec<f32>, Why>>, held: Vec<f32>, at: usize, over: bool }
impl Reader {
    pub fn open(path: &Path) -> Reader {
        // Some seconds ahead, no more.
        let (tell, from) = mpsc::sync_channel(16);
        let path = path.to_path_buf();
        thread::spawn(move || {
            let mut some = Vec::with_capacity(RATE);
            let done = all(&path, |sound| {
                some.extend_from_slice(sound);
                // Nobody listens any more: the rest is decoded for nothing, but the program is ending then.
                if some.len() >= RATE { let _ = tell.send(Ok(std::mem::take(&mut some))); }
            });
            let _ = tell.send(done.map(|()| some));
        });
        Reader::of(from)
    }
    fn of(from: mpsc::Receiver<Result<Vec<f32>, Why>>) -> Reader { Reader { from, held: Vec::new(), at: 0, over: false } }

    /// Have at least so much at hand, unless the recording is over.
    fn fill(&mut self, much: usize) -> Result<(), Why> {
        while self.held.len() < much && !self.over {
            match self.from.recv() { Ok(some) => self.held.extend(some?), Err(_) => self.over = true }
        }
        Ok(())
    }

    /// Leave out what comes before `to`, a place in samples; but of these stretches, in order, keep the sound.
    pub fn skip(&mut self, to: usize, keep: &[(usize, usize)]) -> Result<Vec<Vec<f32>>, Why> {
        let mut kept = vec![Vec::new(); keep.len()];
        while self.at < to {
            self.fill(1)?;
            if self.held.is_empty() { break }
            let some = self.held.len().min(to - self.at);
            for (k, out) in keep.iter().zip(&mut kept) {
                let place = |p: usize| p.clamp(self.at, self.at + some) - self.at;
                if place(k.0) < place(k.1) { out.extend_from_slice(&self.held[place(k.0)..place(k.1)]) }
            }
            self.held.drain(..some);
            self.at += some;
        }
        Ok(kept)
    }

    /// The next part: where it starts, and its sound.  About `long`, or all there is left when that is little more
    /// (`spare`).  Nothing when the recording is over.
    pub fn part(&mut self, long: usize, spare: usize) -> Result<Option<(usize, Vec<f32>)>, Why> {
        self.fill(long + spare + 1)?;
        if self.held.is_empty() { return Ok(None) }
        let end = if self.held.len() <= long + spare { self.held.len() } else { long.saturating_sub(NEAR_THE_END) + quietest(&self.held[long.saturating_sub(NEAR_THE_END)..long]) };
        let rest = self.held.split_off(end);
        let (from, part) = (self.at, std::mem::replace(&mut self.held, rest));
        self.at += part.len();
        Ok(Some((from, part)))
    }
}

/// The middle of the quietest moment.
fn quietest(sound: &[f32]) -> usize {
    const STEP: usize = RATE / 100;
    let loud: Vec<f32> = sound.chunks(STEP).map(|c| c.iter().map(|s| s * s).sum()).collect();
    let n = (QUIET / STEP).min(loud.len());
    let least = loud.windows(n.max(1)).enumerate().min_by(|a, b| a.1.iter().sum::<f32>().total_cmp(&b.1.iter().sum())).map_or(0, |(i, _)| i);
    ((least + n / 2) * STEP).clamp(1.min(sound.len()), sound.len())
}

/// How long a recording is, in seconds, by going through the file without decoding it.  What the file says of itself
/// may be a guess, as in an MP3, or missing.
pub fn length(path: &Path) -> Result<f64, Why> {
    let (mut format, id) = open(path)?;
    let base = format.tracks().iter().find(|t| t.id == id).and_then(|t| t.time_base);
    let mut ticks = 0_u64;
    while let Ok(Some(packet)) = format.next_packet() { if packet.track_id == id { ticks += packet.dur.get() } }
    let Some(base) = base.filter(|_| ticks > 0) else {
        // It does not say: then it is decoded to be counted.
        let mut time = 0.0;
        each(path, |sound, rate| time += sound.len() as f64 / rate as f64)?;
        return Ok(time);
    };
    Ok(ticks as f64 * base.numer.get() as f64 / base.denom.get() as f64)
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
    let (mut format, id) = open(path)?;
    let track = format.tracks().iter().find(|t| t.id == id).ok_or(Why::NoSound)?;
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

/// A file as it is packed, and which track in it has the sound.
fn open(path: &Path) -> Result<(Box<dyn FormatReader>, u32), Why> {
    let file = File::open(path).map_err(|_| Why::Unreadable)?;
    let mut hint = Hint::new();
    if let Some(e) = path.extension().and_then(|e| e.to_str()) { hint.with_extension(e); }
    let stream = MediaSourceStream::new(Box::new(file), Default::default());
    let format = symphonia::default::get_probe().probe(&hint, stream, FormatOptions::default(), MetadataOptions::default()).map_err(|_| Why::UnknownFormat)?;
    let id = format.default_track(TrackType::Audio).ok_or(Why::NoSound)?.id;
    Ok((format, id))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A recording that says its own time, a thousandth for each sample, and is quiet where `quiet` says.
    fn reader(long: usize, quiet: &[usize]) -> (Reader, Vec<f32>) {
        let sound: Vec<f32> = (0..long).map(|i| if quiet.iter().any(|q| (*q..q + QUIET).contains(&i)) { 0.0 } else { 0.5 + (i % 1000) as f32 / 10_000.0 }).collect();
        let (tell, from) = mpsc::sync_channel(4);
        let given = sound.clone();
        thread::spawn(move || for c in given.chunks(7_001) { if tell.send(Ok(c.to_vec())).is_err() { break } });
        (Reader::of(from), sound)
    }

    #[test]
    fn the_parts_are_the_whole_recording_and_end_where_it_is_quiet() {
        let quiet = [55 * RATE, 100 * RATE];
        let (mut r, sound) = reader(130 * RATE, &quiet);
        let (mut all, mut ends) = (Vec::new(), Vec::new());
        while let Some((at, part)) = r.part(60 * RATE, 10 * RATE).unwrap() { assert_eq!(at, all.len()); all.extend(part); ends.push(all.len()) }
        assert!(all == sound, "nothing is lost, and nothing comes twice");
        assert!((quiet[0]..quiet[0] + QUIET).contains(&ends[0]) && (quiet[1]..quiet[1] + QUIET).contains(&ends[1]), "{ends:?}");
        assert_eq!(ends.len(), 3);
    }

    #[test]
    fn a_little_that_is_left_comes_along() {
        let (mut r, sound) = reader(65 * RATE, &[40 * RATE]);
        assert_eq!(r.part(60 * RATE, 10 * RATE).unwrap().unwrap().1.len(), sound.len());
        assert!(r.part(60 * RATE, 10 * RATE).unwrap().is_none());
    }

    #[test]
    fn what_is_skipped_can_be_kept_in_pieces() {
        let (mut r, sound) = reader(20 * RATE, &[]);
        // The last stretch goes past where the reading starts, and is kept as far as that.
        let kept = r.skip(9 * RATE, &[(100, 30_000), (5, 6), (8 * RATE, 10 * RATE)]).unwrap();
        assert!(kept[0] == sound[100..30_000] && kept[1] == sound[5..6] && kept[2] == sound[8 * RATE..9 * RATE]);
        let (at, rest) = r.part(60 * RATE, 0).unwrap().unwrap();
        assert!(at == 9 * RATE && rest == sound[at..]);
        assert_eq!(reader(RATE, &[]).0.skip(5 * RATE, &[]).unwrap().len(), 0, "past the end");
    }
}
