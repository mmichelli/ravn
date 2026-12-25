//! The part of Ravn that listens to a recording: a program of its own, which
//! prints what it hears as lines of JSON (`ravn_core::engine::Event`).
//!
//!   ravn-engine RECORDING --models DIR [--languages no,en] [--speakers N] [--from SECONDS] [--threads N]
//!
//! For trying things out, `--apart` sets how different two voices must be, and `--explain`
//! tells on standard error how long each part took.
//!
//!   ravn-engine --get --models DIR [--languages no,en]
//!
//! downloads the models those languages need, and is the only thing that opens a connection;
//! `--take` in its place only takes those that Elg has on this computer.
//!
//!   ravn-engine --waves RECORDING
//!
//! says how loud the recording is all the way through, for the window to draw.
//! Without any of these it reads the recording and the models, and writes to standard output, and
//! opens no other file.  It ends when nobody reads what it prints.

mod get;
mod sound;
mod speech;

use ravn_core::{engine::{Event, Why}, Turn};
use sound::RATE;
use speech::Heard;
use std::{collections::BTreeMap, io::Write, path::Path, sync::{mpsc, Arc, Mutex}};

/// A turn is not made longer than this when there is a sentence to end it at, in seconds.
const LONG: f64 = 45.0;
/// A silence this long after a sentence begins a new paragraph.
const PAUSE: f64 = 2.5;
/// How different two voices must sound to be two people, when nobody has said how many there are.
const APART: f32 = 0.85;
/// Stretches of speech no further apart than this are transcribed together, up to so much at once, in samples.
/// With 14 seconds at once instead of 8, NB-Whisper left out a sixth of the words of a Norwegian phone call.
const NEAR: usize = RATE;
const AT_ONCE: usize = RATE * 8;
/// This much speech without a word written for it is listened to again, in seconds.
const MISSED: f64 = 2.0;
/// What stands where somebody speaks and the model wrote nothing: nobody is to think it is all there.
const UNHEARD: &str = "[…]";
/// How many threads one stretch of speech is transcribed with.  More stretches at once do more than more threads on one.
const EACH: i32 = 2;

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

/// Voices change between sentences.  One or two words cut from the sentence they stand in are
/// said by whoever says the rest of it.
fn whole_sentences(heard: &[Heard], speakers: &mut [Option<usize>]) {
    let ends = |i: usize| heard[i].0.ends_with(['.', '?', '!', '…']);
    let mut from = 0;
    while from < heard.len() {
        let to = (from..heard.len()).find(|&i| ends(i)).unwrap_or(heard.len() - 1);
        let mut at = from;
        while at <= to {
            let next = (at..=to).find(|&i| speakers[i] != speakers[at]).unwrap_or(to + 1);
            // The longer of its neighbours in the sentence.
            let run = |i: usize, step: isize| (0..).map(|n| i as isize + n * step).take_while(|&j| j >= from as isize && j <= to as isize && speakers[j as usize] == speakers[i]).count();
            let (left, right) = (if at > from { run(at - 1, -1) } else { 0 }, if next <= to { run(next, 1) } else { 0 });
            if next - at <= 2 && left.max(right) > next - at {
                let who = if left >= right { speakers[at - 1] } else { speakers[next] };
                speakers[at..next].fill(who);
            }
            at = next;
        }
        from = to + 1;
    }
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
        whole_sentences(&heard, &mut speakers);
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
    if args[0] == "--take" { get::take(models, &languages); say(&Event::Done); return Ok(()) }
    if args[0] == "--get" {
        let mut last = u64::MAX;
        // Said for every quarter of a percent.
        get::get(models, &languages, |done, all| if done == all || done.abs_diff(last) > all / 400 { last = done; say(&Event::Fetching { done, all }) })?;
        say(&Event::Done);
        return Ok(());
    }
    if args[0] == "--waves" {
        sound::waves(Path::new(args.get(1).ok_or(Why::Unreadable)?), |at, letters| say(&Event::Waves { at, letters }))?;
        say(&Event::Done);
        return Ok(());
    }
    if args[0] == "--voice" {
        let which: Vec<(f64, f64)> = arg("--at").map(|a| a.split(',').filter_map(|p| { let (a, z) = p.split_once('-')?; Some((a.parse().ok()?, z.parse().ok()?)) }).collect()).unwrap_or_default();
        let sound = sound::stretches(Path::new(args.get(1).ok_or(Why::Unreadable)?), &which)?;
        say(&Event::Like { voices: speech::Likeness::open(models, 2).ok_or(Why::Models)?.of(&sound).map(|v| (0, v)).into_iter().collect() });
        say(&Event::Done);
        return Ok(());
    }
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
    let voices = if count == Some(1) { vec![(0.0, sound.len() as f64 / RATE as f64, 0)] } else {
        let mut last = -1.0;
        speech::voices(models, &sound, count, threads, apart, |done| if done - last >= 0.01 { last = done; say(&Event::Voices { done }) }).ok_or(Why::Models)?
    };
    took("voices told apart");
    if args.iter().any(|a| a == "--know") {
        let like = speech::Likeness::open(models, threads).ok_or(Why::Models)?;
        let many = voices.iter().map(|v| v.2 + 1).max().unwrap_or(0);
        say(&Event::Like { voices: (0..many).filter_map(|who| {
            let of: Vec<(f64, f64)> = voices.iter().filter(|v| v.2 == who).map(|v| (v.0, v.1)).collect();
            let place = |t: f64| ((t * RATE as f64) as usize).min(sound.len());
            let said: Vec<f32> = ravn_core::voices::best(&of).iter().flat_map(|&(a, z)| &sound[place(a)..place(z)]).copied().collect();
            Some((who, like.of(&said)?))
        }).collect() });
    }
    // Not before now: hours of sound and the models for telling voices apart fill the memory as it is.
    let speech = speech::Models::open(models, &languages, threads.min(EACH)).ok_or(Why::Models)?;
    took("models open");
    let skip = ((from.max(0.0) * RATE as f64) as usize).min(sound.len());
    let mut turns = Turns { voices, words: Vec::new(), speaker: None, lang: String::new(), out: Vec::new() };
    let hands = (threads / EACH).max(1) as usize;
    std::thread::scope(|scope| {
        // Found in order, written down several at a time, and put together in order again.
        let (give, take) = mpsc::sync_channel::<(usize, Vec<(f64, f64)>, String)>(hands);
        let (take, (tell, told)) = (Arc::new(Mutex::new(take)), mpsc::channel());
        for _ in 0..hands {
            let (take, tell, speech, sound) = (take.clone(), tell.clone(), &speech, &sound);
            scope.spawn(move || loop {
                let Ok((n, stretches, lang)) = take.lock().expect("nobody panics with it").recv() else { break };
                let heard = all_of(&stretches, |from, to| {
                    let range = (from * RATE as f64) as usize..((to * RATE as f64) as usize).min(sound.len());
                    speech.write(&sound[range], &lang).into_iter().map(|(t, a, b, sure)| (t, from + a, from + b, sure)).collect()
                });
                if tell.send((n, heard, lang)).is_err() { break }
            });
        }
        drop((take, tell));
        let (speech, sound) = (&speech, &sound);
        let found = scope.spawn(move || {
            let (mut n, mut lang) = (0, String::new());
            let seconds = |p: &speech::Piece| (p.start as f64 / RATE as f64, p.end as f64 / RATE as f64);
            let mut send = |(all, lang): (Vec<speech::Piece>, String)| { let _ = give.send((n, all.iter().map(seconds).collect(), lang)); n += 1; };
            let mut held: Option<(Vec<speech::Piece>, String)> = None;
            let done = speech::pieces(models, &sound[skip..], |piece| {
                let piece = skip + piece.start..skip + piece.end;
                lang = speech.language(&sound[piece.clone()], &lang);
                match &mut held {
                    // Neighbours are written down together: the model hears more of what is being talked about.
                    Some((all, of)) if *of == lang && piece.start.saturating_sub(all[all.len() - 1].end) < NEAR && piece.end - all[0].start <= AT_ONCE => all.push(piece),
                    _ => if let Some(full) = held.replace((vec![piece], lang.clone())) { send(full) },
                }
            });
            if let Some(last) = held { send(last) }
            done
        });
        let (mut early, mut next) = (BTreeMap::new(), 0);
        for (n, heard, lang) in told {
            early.insert(n, (heard, lang));
            while let Some((heard, lang)) = early.remove(&next) {
                next += 1;
                turns.add(heard, &lang);
                for (turn, heard) in turns.out.drain(..) { say(&Event::Turn { turn, heard }) }
            }
        }
        found.join().ok().flatten()
    }).ok_or(Why::Models)?;
    turns.close();
    for (turn, heard) in turns.out.drain(..) { say(&Event::Turn { turn, heard }) }
    took("transcribed");
    say(&Event::Done);
    Ok(())
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() || (args[0].starts_with("--") && !["--get", "--take", "--waves", "--voice"].contains(&args[0].as_str())) { eprintln!("ravn-engine RECORDING --models DIR [--languages no,en] [--speakers N] [--from SECONDS] [--threads N]"); std::process::exit(2) }
    if let Err(why) = run(&args) { say(&Event::Failed { why }); std::process::exit(1) }
}

/// Where there is speech and no words, in seconds: at least MISSED of it in one place.
fn missed(speech: &[(f64, f64)], heard: &[Heard]) -> Vec<(f64, f64)> {
    let mut out = Vec::new();
    for &(from, to) in speech {
        let mut at = from;
        for w in heard.iter().filter(|w| w.2 > from && w.1 < to) {
            if w.1 - at >= MISSED { out.push((at, w.1)) }
            at = at.max(w.2);
        }
        if to - at >= MISSED { out.push((at, to)) }
    }
    out
}

/// The words of some stretches of speech.  A model may stop before the end or skip a part, and says
/// nothing about it: what it left out is given to it once more by itself.
fn all_of(speech: &[(f64, f64)], mut write: impl FnMut(f64, f64) -> Vec<Heard>) -> Vec<Heard> {
    let (Some(first), Some(last)) = (speech.first(), speech.last()) else { return Vec::new() };
    let mut heard = write(first.0, last.1);
    for (from, to) in missed(speech, &heard) {
        // Only what falls in the hole: the edges are written already.
        heard.extend(write(from, to).into_iter().filter(|w| (w.1 + w.2) / 2.0 >= from && (w.1 + w.2) / 2.0 <= to));
        heard.sort_by(|a, b| a.1.total_cmp(&b.1));
    }
    heard.extend(missed(speech, &heard).into_iter().map(|(from, to)| (UNHEARD.to_string(), from, to, 0.0)));
    heard.sort_by(|a, b| a.1.total_cmp(&b.1));
    for i in 1..heard.len() { let start = heard[i].1; let w = &mut heard[i - 1]; w.2 = w.2.min(start).max(w.1) }
    heard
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

    #[test]
    fn what_a_model_left_out_is_asked_for_again_and_marked_when_it_stays_away() {
        let mut asked = Vec::new();
        let all = all_of(&[(0.0, 4.0), (5.0, 12.0)], |from, to| {
            asked.push((from, to));
            if asked.len() == 1 { said("one two three four", 0.0) } else if from < 6.0 { said("five six", 5.0) } else { vec![] }
        });
        assert_eq!(asked, [(0.0, 12.0), (5.0, 12.0)]);
        assert_eq!(all.iter().map(|w| w.0.as_str()).collect::<Vec<_>>(), ["one", "two", "three", "four", "five", "six", UNHEARD]);
        assert_eq!(all.last().unwrap().3, 0.0);
    }

    #[test]
    fn a_pause_is_not_missing_speech() {
        assert!(missed(&[(0.0, 2.0), (9.0, 11.0)], &[said("a b", 0.0), said("c d", 9.0)].concat()).is_empty());
    }

    #[test]
    fn a_word_or_two_stay_with_their_sentence_and_whole_answers_do_not() {
        let try_it = |text: &str, who: &[usize]| {
            let mut speakers: Vec<_> = who.iter().map(|w| Some(*w)).collect();
            whole_sentences(&said(text, 0.0), &mut speakers);
            speakers.into_iter().map(|s| s.unwrap()).collect::<Vec<_>>()
        };
        assert_eq!(try_it("Nå er stiene her.", &[0, 1, 1, 1]), [1, 1, 1, 1]);
        assert_eq!(try_it("Er du der? Ja. Fint da.", &[0, 0, 0, 1, 0, 0]), [0, 0, 0, 1, 0, 0]);
        assert_eq!(try_it("vi skal dit i morgen tidlig", &[0, 0, 0, 1, 1, 1]), [0, 0, 0, 1, 1, 1]);
        assert_eq!(try_it("jeg tror det er bra", &[0, 0, 1, 0, 0]), [0, 0, 0, 0, 0]);
        assert_eq!(try_it("Ja", &[1]), [1]);
    }
}
