//! The models: finding speech, telling voices and languages apart, and writing down what is said.

use crate::sound::RATE;
use ravn_core::doc::UNKNOWN;
use sherpa_onnx::*;
use std::{path::{Path, PathBuf}, sync::{atomic::{AtomicBool, Ordering::Relaxed}, Arc, Mutex}};

pub const VAD: &str = "silero_vad.onnx";
pub const VOICE: &str = "speaker.onnx";
pub const TURNS: &str = "sherpa-onnx-pyannote-segmentation-3-0/model.onnx";
const PARAKEET: &str = "sherpa-onnx-nemo-parakeet-tdt-0.6b-v3-int8";
const NORWEGIAN: &str = "nb-whisper-small-words";
const TINY: &str = "sherpa-onnx-whisper-tiny";

fn file(dir: &Path, name: &str) -> Option<String> { Some(dir.join(name)).filter(|p| p.is_file()).map(|p| p.display().to_string()) }

/// A stretch with somebody speaking in it, in samples.
pub type Piece = std::ops::Range<usize>;

/// A hiss nobody would hear, the same every time, for the model that finds speech; only that model gets it.  An MP3
/// has nothing at all where its maker thought nobody listens, and there the model took talk for silence: of 599 words
/// in four minutes 468 were written, and with this 597.  Three times as loud it fills the pauses in a phone call, and
/// the stretches become too long for NB-Whisper.
const HISS: f32 = 3e-4;
fn hiss() -> impl FnMut() -> f32 {
    let mut n = 1u32;
    move || { n ^= n << 13; n ^= n >> 17; n ^= n << 5; (n as f32 / u32::MAX as f32 * 2.0 - 1.0) * HISS }
}

/// The stretches of speech in `sound`, none longer than 20 seconds.
pub fn pieces(models: &Path, sound: &[f32], mut each: impl FnMut(Piece)) -> Option<()> {
    let config = VadModelConfig {
        silero_vad: SileroVadModelConfig { model: file(models, VAD), threshold: 0.5, min_silence_duration: 0.5, min_speech_duration: 0.2, max_speech_duration: 20.0, window_size: 512 },
        sample_rate: RATE as i32, num_threads: 1, ..Default::default()
    };
    config.silero_vad.model.as_ref()?;
    let vad = VoiceActivityDetector::create(&config, 60.0)?;
    let mut drain = |vad: &VoiceActivityDetector| while !vad.is_empty() {
        let Some(s) = vad.front() else { break };
        let start = s.start().max(0) as usize;
        let piece = start..(start + s.samples().len()).min(sound.len());
        vad.pop();
        each(piece);
    };
    let mut hiss = hiss();
    let mut heard = [0.0; 512];
    for window in sound.chunks_exact(512) {
        for (h, s) in heard.iter_mut().zip(window) { *h = s + hiss() }
        vad.accept_waveform(&heard);
        drain(&vad)
    }
    vad.flush();
    drain(&vad);
    Some(())
}

/// Who speaks when: start, end, and which voice, numbered as they are first heard.
/// `count` is how many people there are, when the user has said so.
pub fn voices(models: &Path, sound: &[f32], count: Option<usize>, threads: i32, apart: f32, step: f32, mut done: impl FnMut(f64)) -> Option<Vec<(f64, f64, usize)>> {
    let mut config = OfflineSpeakerDiarizationConfig::default();
    config.segmentation.pyannote.model = Some(file(models, TURNS)?);
    // A quarter of a window at a time: as good as a tenth on what it was tried on, in under half the time.
    config.segmentation.pyannote.window_shift_ratio = step;
    config.segmentation.num_threads = threads;
    config.embedding = SpeakerEmbeddingExtractorConfig { model: Some(file(models, VOICE)?), num_threads: threads, ..Default::default() };
    config.clustering = FastClusteringConfig { num_clusters: count.map_or(-1, |n| n as i32), threshold: apart, ..Default::default() };
    let heard = OfflineSpeakerDiarization::create(&config)?.process_with_callback(sound, |n, of| { done(n as f64 / of.max(1) as f64) })?;
    let mut order: Vec<i32> = Vec::new();
    Some(heard.sort_by_start_time().into_iter().map(|s| {
        let who = order.iter().position(|&o| o == s.speaker).unwrap_or_else(|| { order.push(s.speaker); order.len() - 1 });
        (s.start as f64, s.end as f64, who)
    }).collect())
}

/// What a voice is like: numbers that are near each other for the same person.
pub struct Likeness(SpeakerEmbeddingExtractor);
impl Likeness {
    pub fn open(models: &Path, threads: i32) -> Option<Likeness> {
        SpeakerEmbeddingExtractor::create(&SpeakerEmbeddingExtractorConfig { model: Some(file(models, VOICE)?), num_threads: threads, ..Default::default() }).map(Likeness)
    }
    /// Nothing when there is less sound than `least`, in seconds.
    pub fn of(&self, sound: &[f32], least: f64) -> Option<Vec<f32>> {
        if sound.len() < (least * RATE as f64) as usize { return None }
        let stream = self.0.create_stream()?;
        stream.accept_waveform(RATE as i32, sound);
        stream.input_finished();
        self.0.compute(&stream)
    }
}

/// A model may cut a letter such as å in two, and writes each half as a byte: "<0xC3>", "<0xA5>".
/// The letter is put together in the first of the pieces it is in.
fn whole_letters(tokens: &[String]) -> Vec<String> {
    let byte = |t: &str| t.strip_prefix("<0x")?.strip_suffix('>').and_then(|h| u8::from_str_radix(h, 16).ok());
    // A piece may also hold a whole word and end in half a letter: "p<0xC3>".
    let bytes = |t: &str| -> Vec<u8> {
        let (mut out, mut rest) = (Vec::new(), t);
        while !rest.is_empty() {
            match rest.get(..6).and_then(byte) {
                Some(b) => { out.push(b); rest = &rest[6..] }
                None => { let c = rest.chars().next().expect("not empty"); out.extend(c.to_string().bytes()); rest = &rest[c.len_utf8()..] }
            }
        }
        out
    };
    let mut out = vec![String::new(); tokens.len()];
    let (mut held, mut from): (Vec<u8>, usize) = (Vec::new(), 0);
    for (i, t) in tokens.iter().enumerate() {
        if held.is_empty() { from = i }
        held.extend(bytes(t));
        let half = std::str::from_utf8(&held).is_err_and(|e| e.error_len().is_none());
        if half && i + 1 < tokens.len() && held.len() < 64 { continue }
        out[from] = String::from_utf8_lossy(&held).replace('\u{fffd}', "");
        held.clear();
    }
    out
}

/// A word as it was heard: the text, start and end in seconds from the start of the piece, how sure.
pub type Heard = (String, f64, f64, f32);

/// A model that writes, opened when its language is first heard: each takes most of a gigabyte.
struct Slot { config: OfflineRecognizerConfig, open: Mutex<Option<Arc<OfflineRecognizer>>> }
impl Slot {
    fn of(config: OfflineRecognizerConfig) -> Slot { Slot { config, open: Mutex::new(None) } }
    fn get(&self) -> Option<Arc<OfflineRecognizer>> {
        let mut open = self.open.lock().ok()?;
        if open.is_none() { *open = OfflineRecognizer::create(&self.config).map(Arc::new) }
        open.clone()
    }
}

pub struct Models { main: Option<Slot>, norwegian: Option<Slot>, detector: Option<SpokenLanguageIdentification>, languages: Vec<String>, broken: AtomicBool }

impl Models {
    /// The models that `languages` need.  None when one of them is not here.
    pub fn open(dir: &Path, languages: &[String], threads: i32) -> Option<Models> {
        let (any_no, others) = (languages.iter().any(|l| norwegian(l)), languages.is_empty() || languages.iter().any(|l| !norwegian(l)));
        let open = |set: &dyn Fn(&mut OfflineRecognizerConfig, PathBuf) -> Option<()>, folder: &str| {
            let mut c = OfflineRecognizerConfig { decoding_method: Some("greedy_search".into()), ..Default::default() };
            c.model_config.num_threads = threads;
            c.model_config.provider = Some("cpu".into());
            set(&mut c, dir.join(folder))?;
            Some(Slot::of(c))
        };
        let main = if others { Some(open(&|c, d| {
            c.model_config.transducer = OfflineTransducerModelConfig { encoder: Some(file(&d, "encoder.int8.onnx")?), decoder: Some(file(&d, "decoder.int8.onnx")?), joiner: Some(file(&d, "joiner.int8.onnx")?) };
            c.model_config.tokens = Some(file(&d, "tokens.txt")?);
            c.model_config.model_type = Some("nemo_transducer".into());
            Some(())
        }, PARAKEET)?) } else { None };
        let nb = if any_no { Some(open(&|c, d| {
            c.model_config.whisper = OfflineWhisperModelConfig { encoder: Some(file(&d, "nb-whisper-small-encoder.int8.onnx")?), decoder: Some(file(&d, "nb-whisper-small-decoder.int8.onnx")?),
                language: Some("no".into()), task: Some("transcribe".into()), tail_paddings: -1, enable_token_timestamps: true, ..Default::default() };
            c.model_config.tokens = Some(file(&d, "nb-whisper-small-tokens.txt")?);
            Some(())
        }, NORWEGIAN)?) } else { None };
        let detector = if main.is_some() && nb.is_some() {
            let tiny = dir.join(TINY);
            let mut c = SpokenLanguageIdentificationConfig::default();
            c.whisper.encoder = Some(file(&tiny, "tiny-encoder.int8.onnx")?);
            c.whisper.decoder = Some(file(&tiny, "tiny-decoder.int8.onnx")?);
            Some(SpokenLanguageIdentification::create(&c)?)
        } else { None };
        let languages: Vec<String> = languages.iter().map(|l| if norwegian(l) { "no".into() } else { l.clone() }).collect();
        Some(Models { main, norwegian: nb, detector, languages, broken: AtomicBool::new(false) })
    }

    /// A model could not be opened.  What was written since is not to be trusted.
    pub fn broken(&self) -> bool { self.broken.load(Relaxed) }

    /// The language of a piece: what it sounds like, or for a short one, that of the piece before.
    pub fn language(&self, samples: &[f32], before: &str) -> String {
        let last = if before.is_empty() { self.languages.first().cloned().unwrap_or_default() } else { before.to_string() };
        let Some(d) = self.detector.as_ref().filter(|_| samples.len() > 2 * RATE) else { return last };
        let stream = d.create_stream();
        stream.accept_waveform(RATE as i32, samples);
        let Some(found) = d.compute(&stream).map(|f| f.lang) else { return last };
        // Its neighbours are what a small model takes Norwegian for.
        let found = if matches!(found.as_str(), "nn" | "da" | "sv") && !self.languages.contains(&found) { "no".to_string() } else { found };
        if self.languages.contains(&found) { found } else { last }
    }

    /// What is said in a piece in `language`.  Several may be asked for at once.
    pub fn write(&self, samples: &[f32], language: &str) -> Vec<Heard> {
        let norwegian = self.main.is_none() || (language == "no" && self.norwegian.is_some());
        let Some(model) = (if norwegian { self.norwegian.as_ref() } else { self.main.as_ref() }).and_then(Slot::get) else { self.broken.store(true, Relaxed); return Vec::new() };
        let stream = model.create_stream();
        // The library stops a Whisper at six tokens a second, which cuts quick Norwegian speech short.
        if norwegian { stream.set_option("max_tokens_per_second", "12") }
        stream.accept_waveform(RATE as i32, samples);
        model.decode(&stream);
        let Some(r) = stream.get_result() else { return Vec::new() };
        words(&r.tokens, r.timestamps.as_deref().unwrap_or_default(), r.durations.as_deref().unwrap_or_default(), &r.ys_log_probs, &r.text, samples.len() as f64 / RATE as f64)
    }
}

pub fn norwegian(l: &str) -> bool { matches!(l, "no" | "nb" | "nn") }

/// Put the pieces of words a model writes together to words.  Each begins with a space.
fn words(tokens: &[String], starts: &[f32], lengths: &[f32], logs: &[f32], text: &str, whole: f64) -> Vec<Heard> {
    if starts.len() != tokens.len() || tokens.is_empty() {
        // No times: they are shared out over the piece by the length of the words.
        let all: Vec<&str> = text.split_whitespace().collect();
        let letters: usize = all.iter().map(|w| w.chars().count() + 1).sum();
        let mut at = 0.0;
        return all.iter().map(|w| { let from = at; at += whole * (w.chars().count() + 1) as f64 / letters as f64; (w.to_string(), from, at, UNKNOWN) }).collect();
    }
    let tokens = whole_letters(tokens);
    let mut out: Vec<Heard> = Vec::new();
    for (i, t) in tokens.iter().enumerate() {
        let start = starts[i] as f64;
        let end = lengths.get(i).map(|d| start + *d as f64).filter(|e| *e > start).or(starts.get(i + 1).map(|n| *n as f64)).unwrap_or(whole).clamp(start, whole.max(start));
        let sure = logs.get(i).map_or(UNKNOWN, |l| l.exp());
        let piece = t.trim();
        if piece.is_empty() { continue }
        let mark = piece.chars().all(|c| c.is_ascii_punctuation() || "…«»”“".contains(c));
        match out.last_mut() {
            // A mark belongs to the word before it, and says nothing about how sure that word is.
            Some(w) if !t.starts_with([' ', '▁']) => { w.0.push_str(piece); if !mark { w.2 = end; w.3 = w.3.min(sure) } }
            _ => out.push((piece.to_string(), start, end, sure)),
        }
    }
    // Times go forwards, and no word runs into the next.
    for i in 0..out.len() {
        let next = out.get(i + 1).map_or(f64::MAX, |n| n.1);
        let w = &mut out[i];
        w.2 = w.2.min(next).max(w.1);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    fn t(s: &[&str]) -> Vec<String> { s.iter().map(|s| s.to_string()).collect() }

    #[test]
    fn pieces_of_words_are_put_together_with_the_time_and_doubt_of_all_of_them() {
        let w = words(&t(&[" Tr", "om", "sø", ".", " Ja"]), &[1.0, 1.2, 1.4, 1.6, 2.0], &[0.2, 0.2, 0.2, 0.1, 0.3], &[0.0, -2.3, 0.0, -9.0, 0.0], "", 5.0);
        assert_eq!((w[0].0.as_str(), w[0].1 as f32, w[0].2 as f32), ("Tromsø.", 1.0, 1.6));
        assert!((w[0].3 - 0.1).abs() < 0.01, "as doubtful as its worst part, and the full stop does not count");
        assert_eq!(w[1].0, "Ja");
    }

    #[test]
    fn a_letter_in_two_halves_is_one_letter() {
        assert_eq!(whole_letters(&t(&[" mer", " p", "<0xC3>", "<0xA5>", " b", "l<0xC3>", "<0xA5>", "<0xC3>"])).concat(), " mer på blå");
        let w = words(&t(&[" p", "<0xC3>", "<0xA5>", " ja"]), &[0.0, 0.1, 0.2, 0.5], &[], &[], "", 1.0);
        assert_eq!((w[0].0.as_str(), w[1].0.as_str(), w[0].2 as f32), ("på", "ja", 0.2));
    }

    #[test]
    fn without_times_they_are_shared_out() {
        let w = words(&t(&["x"]), &[], &[], &[], "to ord", 6.0);
        assert_eq!(w.iter().map(|w| w.0.as_str()).collect::<Vec<_>>(), ["to", "ord"]);
        assert!(w[0].2 <= w[1].1 && (w[1].2 - 6.0).abs() < 1e-6);
    }

    #[test]
    fn the_hiss_is_faint_and_leans_neither_way() {
        let mut hiss = hiss();
        let some: Vec<f32> = (0..100_000).map(|_| hiss()).collect();
        assert!(some.iter().all(|h| h.abs() <= HISS) && some.iter().any(|h| h.abs() > 0.9 * HISS));
        assert!((some.iter().sum::<f32>() / some.len() as f32).abs() < 1e-5);
    }
}
