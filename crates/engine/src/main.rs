//! The part of Ravn that listens to a recording: a program of its own, which
//! prints what it hears as lines of JSON (`ravn_core::engine::Event`).
//!
//!   ravn-engine RECORDING --models DIR [--languages no,en] [--speakers N] [--from SECONDS] [--threads N]
//!
//! For trying things out, `--apart` sets how different two voices must be, and `--explain`
//! tells on standard error how long each part took.
//!
//! It reads the recording and the models, and writes to standard output.  It opens no other
//! file and no network connection.  It ends when nobody reads what it prints.

mod sound;
mod speech;

use ravn_core::{engine::{Event, Why}, Turn};
use sound::RATE;
use speech::Heard;
use std::{io::Write, path::Path};

/// A turn is not made longer than this when there is a sentence to end it at, in seconds.
const LONG: f64 = 45.0;
/// A silence this long after a sentence begins a new paragraph.
const PAUSE: f64 = 2.5;
/// How different two voices must sound to be two people, when nobody has said how many there are.
const APART: f32 = 0.6;

fn say(e: &Event) {
    let mut out = std::io::stdout().lock();
    // The window is gone: so is the reason to go on.
    if serde_json::to_writer(&mut out, e).is_err() || out.write_all(b"\n").and_then(|()| out.flush()).is_err() { std::process::exit(0) }
}

/// Who says a word: the voice that has most of it, or else the nearest.
fn who(voices: &[(f64, f64, usize)], from: f64, to: f64) -> Option<usize> {
    // They are in the order they start, and may overlap.
    let end = voices.partition_point(|v| v.0 < to);
    let near = &voices[end.saturating_sub(12)..(end + 1).min(voices.len())];
    near.iter().map(|v| (v.1.min(to) - v.0.max(from), v.2)).max_by(|a, b| a.0.total_cmp(&b.0)).filter(|(over, _)| *over > -3.0).map(|(_, who)| who)
}

/// Gathers words into turns.
struct Turns { voices: Vec<(f64, f64, usize)>, words: Vec<Heard>, speaker: Option<usize>, lang: String, out: Vec<(Turn, f64)> }

impl Turns {
    fn close(&mut self) {
        if self.words.is_empty() { return }
        let turn = Turn::heard(self.speaker, &self.lang, &std::mem::take(&mut self.words));
        let end = turn.ends();
        self.out.push((turn, end));
    }
    fn add(&mut self, heard: Vec<Heard>, lang: &str) {
        let mut speakers: Vec<Option<usize>> = heard.iter().map(|w| who(&self.voices, w.1, w.2)).collect();
        // One word in the middle of somebody's sentence is theirs too: voices change between sentences.
        for i in 1..speakers.len().saturating_sub(1) {
            if speakers[i - 1] == speakers[i + 1] && !heard[i - 1].0.ends_with(['.', '?', '!']) { speakers[i] = speakers[i - 1] }
        }
        for (w, speaker) in heard.into_iter().zip(speakers) {
            if let Some(last) = self.words.last() {
                let ended = last.0.ends_with(['.', '?', '!', '…']);
                let long = w.1 - self.words[0].1 > LONG;
                if speaker != self.speaker || lang != self.lang || (ended && (long || w.1 - last.2 > PAUSE)) { self.close() }
            }
            if self.words.is_empty() { self.speaker = speaker; self.lang = lang.into() }
            self.words.push(w);
        }
    }
}

fn run(args: &[String]) -> Result<(), Why> {
    let arg = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1));
    let models = Path::new(arg("--models").map_or("models", String::as_str));
    let languages: Vec<String> = arg("--languages").map(|l| l.split(',').filter(|s| !s.is_empty()).map(str::to_string).collect()).unwrap_or_default();
    let count = arg("--speakers").and_then(|n| n.parse().ok()).filter(|n| *n > 0);
    let from: f64 = arg("--from").and_then(|n| n.parse().ok()).unwrap_or(0.0);
    // Two are left for the window, so that typing is as quick as ever while this runs.
    let threads = arg("--threads").and_then(|n| n.parse().ok()).unwrap_or_else(|| std::thread::available_parallelism().map_or(4, |n| n.get()).saturating_sub(2).clamp(1, 8) as i32);

    let apart = arg("--apart").and_then(|n| n.parse().ok()).unwrap_or(APART);
    let explain = args.iter().any(|a| a == "--explain");
    let began = std::time::Instant::now();
    let took = |what: &str| if explain { eprintln!("{:7.2} s  {what}", began.elapsed().as_secs_f64()) };

    let sound = sound::read(Path::new(&args[0]))?;
    took("read");
    say(&Event::Opened { duration: sound.len() as f64 / RATE as f64 });
    let mut speech = speech::Models::open(models, &languages, threads).ok_or(Why::Models)?;
    took("models open");
    let voices = if count == Some(1) { vec![(0.0, sound.len() as f64 / RATE as f64, 0)] } else {
        let mut last = -1.0;
        speech::voices(models, &sound, count, threads, apart, |done| if done - last >= 0.01 { last = done; say(&Event::Voices { done }) }).ok_or(Why::Models)?
    };
    took("voices told apart");
    let skip = ((from.max(0.0) * RATE as f64) as usize).min(sound.len());
    let mut turns = Turns { voices, words: Vec::new(), speaker: None, lang: String::new(), out: Vec::new() };
    speech::pieces(models, &sound[skip..], |piece| {
        let at = (skip + piece.start) as f64 / RATE as f64;
        let (heard, lang) = speech.write(&piece.samples);
        turns.add(heard.into_iter().map(|(t, a, b, sure)| (t, at + a, at + b, sure)).collect(), &lang);
        for (turn, heard) in turns.out.drain(..) { say(&Event::Turn { turn, heard }) }
    }).ok_or(Why::Models)?;
    turns.close();
    for (turn, heard) in turns.out.drain(..) { say(&Event::Turn { turn, heard }) }
    took("transcribed");
    say(&Event::Done);
    Ok(())
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() || args[0].starts_with("--") { eprintln!("ravn-engine RECORDING --models DIR [--languages no,en] [--speakers N] [--from SECONDS] [--threads N]"); std::process::exit(2) }
    if let Err(why) = run(&args) { say(&Event::Failed { why }); std::process::exit(1) }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn said(text: &str, from: f64) -> Vec<Heard> { text.split(' ').enumerate().map(|(i, w)| (w.to_string(), from + i as f64, from + i as f64 + 0.9, 1.0)).collect() }
    fn turns(voices: &[(f64, f64, usize)]) -> Turns { Turns { voices: voices.to_vec(), words: vec![], speaker: None, lang: String::new(), out: vec![] } }

    #[test]
    fn a_turn_ends_where_somebody_else_begins() {
        let mut t = turns(&[(0.0, 3.0, 0), (3.0, 6.0, 1)]);
        t.add(said("Hva tenker du? Jeg er enig.", 0.0), "no");
        t.close();
        assert_eq!(t.out.iter().map(|(t, _)| (t.speaker, t.text.as_str())).collect::<Vec<_>>(), [(Some(0), "Hva tenker du?"), (Some(1), "Jeg er enig.")]);
    }

    #[test]
    fn one_stray_word_in_a_sentence_changes_nobody() {
        let mut t = turns(&[(0.0, 2.0, 0), (2.0, 3.0, 1), (3.0, 6.0, 0)]);
        t.add(said("we went to the harbour then.", 0.0), "en");
        t.close();
        assert_eq!(t.out.len(), 1);
    }

    #[test]
    fn a_word_outside_every_voice_goes_to_the_nearest_unless_it_is_far_away() {
        let v = [(0.0, 2.0, 0), (10.0, 12.0, 1)];
        assert_eq!(who(&v, 2.5, 3.0), Some(0));
        assert_eq!(who(&v, 9.0, 9.5), Some(1));
        assert_eq!(who(&v, 5.9, 6.1), None);
    }

    #[test]
    fn a_long_speech_is_cut_at_a_sentence_and_what_is_reported_as_heard_is_there() {
        let mut t = turns(&[(0.0, 500.0, 0)]);
        t.add(said(&"one two three four five. ".repeat(30).trim_end(), 0.0), "en");
        assert!(t.out.len() >= 2 && t.out.iter().all(|(t, heard)| t.text.ends_with("five.") && *heard == t.ends()));
    }
}
