//! The part of Ravn that listens to a recording: a program of its own, which
//! prints what it hears as lines of JSON (`ravn_core::engine::Event`).
//!
//!   ravn-engine RECORDING --models DIR [--languages no,en] [--speakers N] [--from SECONDS] [--threads N]
//!               [--so-far "0:12.0-15.5,20.1-24.0;1:…"] [--know]
//!
//! It is read a part at a time, and what was heard before `--from` is not listened to again.  `--so-far` says
//! where each voice, by number, spoke in it, so that they keep their numbers.  `--know` has it say what
//! each new voice is like.
//!
//! For trying things out, `--apart` sets how different two voices must be, `--same` how like they must be to be
//! one person in two parts, `--step` how far the window that listens for them moves, `--parts 300,600` how long
//! the first part and the others are, in seconds; `--explain` tells on standard error how long each step took,
//! and `--only-voices` writes no words, but what was found out about the voices there.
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
mod people;
mod sound;
mod speech;

use people::People;
use ravn_core::{engine::{Event, Why}, voices::ENOUGH, Turn};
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

/// How many stretches are transcribed at once, and with how many threads each.  Every one more takes memory to work in;
/// for the Norwegian model a third of a gigabyte, and on four cores it is no quicker for it.
fn hands(threads: i32, languages: &[String]) -> (usize, i32) {
    let norwegian = languages.iter().any(|l| speech::norwegian(l));
    if norwegian && threads <= 4 { (1, threads.max(1)) } else { (((threads + 1) / EACH).max(1) as usize, threads.clamp(1, EACH)) }
}

fn say(e: &Event) {
    let mut out = std::io::stdout().lock();
    // The window is gone: so is the reason to go on.
    if serde_json::to_writer(&mut out, e).is_err() || out.write_all(b"\n").and_then(|()| out.flush()).is_err() { std::process::exit(0) }
}

/// How far the window for telling voices apart moves, in parts of itself.
const STEP: f32 = 0.25;
/// The same two for a recording in parts.  In ten minutes two people who sound alike are easily taken for one, and
/// that cannot be mended; one who was taken for two is put together again by [`People`].  On two made-up hours of 7
/// and 8 people, 92 and 90 % of the time was given to the right one, as with all of the hour at once; with the
/// limits above it was 87 and 71 %.  The longer step is as good here, for half the work.
const APART_IN_PARTS: f32 = 0.65;
const STEP_IN_PARTS: f32 = 0.5;
/// How long the parts are that a recording is read in, in seconds: a short one first, for the first words to come soon.
const PARTS: (f64, f64) = (300.0, 600.0);
/// What is left after a part comes along with it when it is no more than this.
const SPARE: f64 = 300.0;
/// The least of a voice, in seconds, that says anything of what it is like.
const LEAST: f64 = 1.0;
/// Going on after a stop, voices are listened to from a little before.
const BEFORE: f64 = 20.0;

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
        say(&Event::Like { voices: speech::Likeness::open(models, 2).ok_or(Why::Models)?.of(&sound, ENOUGH).map(|v| (0, v)).into_iter().collect() });
        say(&Event::Done);
        return Ok(());
    }
    let from: f64 = arg("--from").and_then(|n| n.parse().ok()).unwrap_or(0.0);
    // One core is left for the window.  This runs at a low priority besides, so two is never too many.
    let threads = arg("--threads").and_then(|n| n.parse().ok()).unwrap_or_else(|| { let cores = num_cpus::get_physical(); cores.saturating_sub(1).clamp(2, if cores > 8 { 6 } else { 4 }) as i32 });

    let explain = args.iter().any(|a| a == "--explain");
    let began = std::time::Instant::now();
    let took = |what: &str| if explain { eprintln!("{:7.2} s  {what}", began.elapsed().as_secs_f64()) };

    let same = arg("--same").and_then(|n| n.parse().ok()).unwrap_or(people::SAME);
    let (first, others) = arg("--parts").and_then(|p| { let (a, b) = p.split_once(',')?; Some((a.parse().ok()?, b.parse().ok()?)) }).unwrap_or(PARTS);
    let only = args.iter().any(|a| a == "--only-voices");
    let know = args.iter().any(|a| a == "--know");
    let samples = |t: f64| (t.max(0.0) * RATE as f64) as usize;

    let path = Path::new(&args[0]);
    let duration = sound::length(path)?;
    took("measured");
    say(&Event::Opened { duration });
    let mut reader = sound::Reader::open(path);
    let mut people = People::new(count, same);
    // A short recording is one part, and is listened to from the start: then the voices need not be matched.
    let spare = SPARE.min(first);
    let whole = duration <= first + spare;
    let apart = arg("--apart").and_then(|n| n.parse().ok()).unwrap_or(if whole { APART } else { APART_IN_PARTS });
    let step = arg("--step").and_then(|n| n.parse().ok()).unwrap_or(if whole { STEP } else { STEP_IN_PARTS });
    let mut like = None;
    if !whole {
        let before = so_far(arg("--so-far").map_or("", String::as_str));
        let places: Vec<(usize, usize)> = before.iter().flat_map(|(_, at)| at).map(|&(a, z)| (samples(a), samples(z))).collect();
        let mut kept = reader.skip(samples(from - BEFORE), &places)?.into_iter();
        if !before.is_empty() { like = Some(speech::Likeness::open(models, threads).ok_or(Why::Models)?) }
        for (number, at) in &before {
            let sound = kept.by_ref().take(at.len()).flatten().collect::<Vec<f32>>();
            people.before(*number, sound.len() as f64 / RATE as f64, like.as_ref().and_then(|l| l.of(&sound, LEAST)));
        }
        took("found where to go on");
    }
    let mut turns = Turns { voices: Vec::new(), words: Vec::new(), speaker: None, lang: String::new(), out: Vec::new() };
    let mut last = String::new();
    let mut nothing = true;
    while let Some((at, sound)) = reader.part(samples(if nothing { first } else { others }), samples(spare))? {
        nothing = false;
        let begins = at as f64 / RATE as f64;
        took(&format!("a part from {begins:.1} s, {:.1} s long", sound.len() as f64 / RATE as f64));
        let mut voices = if count == Some(1) { vec![(0.0, sound.len() as f64 / RATE as f64, 0)] } else {
            let mut last = -1.0;
            speech::voices(models, &sound, count.filter(|_| whole), threads, apart, step, |done| if done - last >= 0.01 { last = done; say(&Event::Voices { done }) }).ok_or(Why::Models)?
        };
        took("voices told apart");
        if count != Some(1) || know {
            if like.is_none() && (know || !whole) { like = Some(speech::Likeness::open(models, threads).ok_or(Why::Models)?) }
            if let Some(like) = &like {
                let many = voices.iter().map(|v| v.2 + 1).max().unwrap_or(0);
                // What each voice is like, from the best of what it says; and how much that is.
                let heard: Vec<(f64, f64, Option<Vec<f32>>)> = (0..many).map(|who| {
                    let of: Vec<(f64, f64)> = voices.iter().filter(|v| v.2 == who).map(|v| (v.0, v.1)).collect();
                    let said: Vec<f32> = ravn_core::voices::best(&of).iter().flat_map(|&(a, z)| &sound[samples(a).min(sound.len())..samples(z).min(sound.len())]).copied().collect();
                    (of.iter().map(|(a, z)| z - a).sum(), said.len() as f64 / RATE as f64, like.of(&said, LEAST))
                }).collect();
                let before = people.count();
                let who: Vec<Option<usize>> = if whole || count == Some(1) { (0..many).map(Some).collect() } else { people.who(&heard.iter().map(|h| (h.0, h.2.clone())).collect::<Vec<_>>()) };
                if count == Some(1) && !whole && people.count() == 0 { people.before(0, 0.0, None) }
                if explain { for (h, w) in heard.iter().zip(&who) { eprintln!("           {:.1} s of a voice is {w:?}", h.0) } }
                if only { eprintln!("PART {}", serde_json::json!({ "at": begins, "voices": voices, "like": heard, "who": who })) }
                if know {
                    let mut new: Vec<(usize, Vec<f32>)> = Vec::new();
                    // The longest of the voices that are one person.
                    let mut order: Vec<usize> = (0..many).collect();
                    order.sort_by(|&a, &b| heard[b].1.total_cmp(&heard[a].1));
                    for v in order {
                        if let (Some(n), Some(l), true) = (who[v], &heard[v].2, heard[v].1 >= ENOUGH) { if n >= before && new.iter().all(|x| x.0 != n) { new.push((n, l.clone())) } }
                    }
                    new.sort_by_key(|x| x.0);
                    if !new.is_empty() || whole { say(&Event::Like { voices: new }) }
                }
                voices = voices.into_iter().filter_map(|(a, z, v)| Some((a, z, who[v]?))).collect();
            }
        }
        turns.voices = voices.into_iter().map(|(a, z, v)| (a + begins, z + begins, v)).collect();
        if only { continue }
        // The models for telling voices apart and those for writing are never open at once, and what a model has
        // taken to work in it keeps until it is closed.  Opening them again takes a hundredth of the time.
        like = None;
        let (hands, each) = hands(threads, &languages);
        let speech = speech::Models::open(models, &languages, each).ok_or(Why::Models)?;
        last = write(models, &speech, &sound, begins, from, hands, last, &mut turns)?;
        took("written down");
    }
    if nothing { return Err(Why::NoSound) }
    turns.close();
    for (turn, heard) in turns.out.drain(..) { say(&Event::Turn { turn, heard }) }
    took("transcribed");
    say(&Event::Done);
    Ok(())
}

/// Leave the computer to the one who is using it.  (On Windows the one who starts this says so.)
fn stand_back() {
    #[cfg(unix)]
    let _ = rustix::process::nice(10);
    // Memory the models are done with is given back, and not kept for each thread: a quarter less, as quick.
    // The library reads this when a program starts, so it starts again, as the same process.
    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    if std::env::var_os("MALLOC_ARENA_MAX").is_none() {
        use std::os::unix::process::CommandExt;
        // Comes back only when it could not: then it goes on as it is.
        if let Ok(me) = std::env::current_exe() { let _ = std::process::Command::new(me).args(std::env::args_os().skip(1)).env("MALLOC_ARENA_MAX", "1").env("MALLOC_TRIM_THRESHOLD_", "0").exec(); }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() || (args[0].starts_with("--") && !["--get", "--take", "--waves", "--voice"].contains(&args[0].as_str())) { eprintln!("ravn-engine RECORDING --models DIR [--languages no,en] [--speakers N] [--from SECONDS] [--threads N]"); std::process::exit(2) }
    stand_back();
    if let Err(why) = run(&args) { say(&Event::Failed { why }); std::process::exit(1) }
}

/// Write down what is said in a part that begins at `begins`, but not what is before `from`.  `last` is the language
/// spoken before it; the one spoken at its end is given back.
#[allow(clippy::too_many_arguments)]
fn write(models: &Path, speech: &speech::Models, sound: &[f32], begins: f64, from: f64, hands: usize, last: String, turns: &mut Turns) -> Result<String, Why> {
    let skip = (((from - begins).max(0.0) * RATE as f64) as usize).min(sound.len());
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
                let heard = heard.into_iter().map(|(t, a, b, sure)| (t, begins + a, begins + b, sure)).collect();
                if tell.send((n, heard, lang)).is_err() { break }
            });
        }
        drop((take, tell));
        let found = scope.spawn(move || {
            let (mut n, mut lang) = (0, last);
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
            done.map(|()| lang)
        });
        let (mut early, mut next) = (BTreeMap::new(), 0);
        for (n, heard, lang) in told {
            if speech.broken() { continue }
            early.insert(n, (heard, lang));
            while let Some((heard, lang)) = early.remove(&next) {
                next += 1;
                turns.add(heard, &lang);
                for (turn, heard) in turns.out.drain(..) { say(&Event::Turn { turn, heard }) }
            }
        }
        let end = found.join().ok().flatten();
        end.filter(|_| !speech.broken())
    }).ok_or(Why::Models)
}

/// What `--so-far` says: for each voice, where it spoke.
fn so_far(said: &str) -> Vec<(usize, Vec<(f64, f64)>)> {
    said.split(';').filter_map(|v| {
        let (n, at) = v.split_once(':')?;
        Some((n.trim().parse().ok()?, at.split(',').filter_map(|p| { let (a, z) = p.split_once('-')?; Some((a.trim().parse().ok()?, z.trim().parse().ok()?)) }).collect()))
    }).collect()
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

    #[test]
    fn a_small_machine_writes_one_thing_at_a_time_when_that_is_as_quick() {
        let l = |s: &str| vec![s.to_string()];
        assert_eq!([hands(1, &l("en")), hands(2, &l("en")), hands(3, &l("en")), hands(6, &l("en"))], [(1, 1), (1, 2), (2, 2), (3, 2)]);
        assert_eq!([hands(2, &l("nb")), hands(3, &l("no")), hands(6, &l("no"))], [(1, 2), (1, 3), (3, 2)]);
    }

    #[test]
    fn who_spoke_before_a_stop_is_understood() {
        assert_eq!(so_far("0:12.0-15.5,20.1-24.0;2:1-2;1:"), [(0, vec![(12.0, 15.5), (20.1, 24.0)]), (2, vec![(1.0, 2.0)]), (1, vec![])]);
        assert_eq!(so_far(""), []);
        assert_eq!(so_far("nobody;0:x-y,3-4"), [(0, vec![(3.0, 4.0)])]);
    }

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
