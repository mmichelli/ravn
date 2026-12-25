//! A transcript written as text: who said what, and when, as people and programs write it down.

use super::spread;
use crate::{doc::UNKNOWN, Doc, Turn};
use serde::Deserialize;
use std::{collections::HashMap, io::Read};

/// Text goes by about this fast, in letters a second, where nobody has said how fast.
const PACE: f64 = 14.0;
/// No Word file has more text than this, in bytes; one that says so is made to fill the memory.
const MOST: u64 = 64 << 20;

/// What a line says apart from its text.
#[derive(Debug, Default, Clone, PartialEq)]
struct Line { start: Option<f64>, end: Option<f64>, who: Option<String>, text: String }

/// "0:03", "1:02:03", "00:01:02.500", "00:01:02-3", at the start of `s`: the seconds, and what follows.
fn clock(s: &str) -> Option<(f64, &str)> {
    let end = s.find(|c: char| !c.is_ascii_digit() && c != ':').unwrap_or(s.len());
    let parts: Vec<&str> = s[..end].split(':').collect();
    if !(2..=3).contains(&parts.len()) || parts[0].is_empty() || parts[0].len() > 3 || parts[1..].iter().any(|p| p.len() != 2 || p.as_bytes()[0] > b'5') { return None }
    let mut time = parts.iter().fold(0.0, |all, p| all * 60.0 + p.parse::<f64>().unwrap_or(0.0));
    let mut rest = &s[end..];
    if let Some(r) = rest.strip_prefix(['.', ',', '-']) {
        let n = r.bytes().take_while(u8::is_ascii_digit).count();
        // "0:03-0:09" is from one time to another, and "0:03." ends a sentence.
        if n > 0 && !r[n..].starts_with(':') { time += r[..n].parse::<f64>().unwrap_or(0.0) / 10_f64.powi(n as i32); rest = &r[n..] }
    }
    Some((time, rest))
}

/// A time the line begins with, or from one time to another; whether it stands in brackets; and what follows.
fn first_time(s: &str) -> Option<(f64, Option<f64>, bool, &str)> {
    let open = s.starts_with(['[', '(', '#', '<']);
    let (start, mut rest) = clock(if open { s[1..].trim_start() } else { s })?;
    let mut end = None;
    let after = rest.trim_start_matches([' ', '-', '–', '—', '>', '→']);
    if after.len() < rest.len() { if let Some((e, r)) = clock(after) { (end, rest) = (Some(e), r) } }
    if open { rest = rest.trim_start().strip_prefix([']', ')', '#', '>'])? } else if rest.starts_with(|c: char| c.is_alphanumeric()) { return None }
    Some((start, end, open, rest.trim_start_matches([' ', '\t', '-', '–', ':'])))
}

/// A time the line ends with, whether it stands in brackets, and what comes before it.
fn last_time(s: &str) -> Option<(f64, bool, &str)> {
    let closed = s.ends_with([']', ')', '#', '>']);
    let inner = if closed { &s[..s.len() - 1] } else { s };
    let at = if closed { inner.rfind(['[', '(', '#', '<'])? } else { inner.rfind([' ', '\t'])? };
    let (time, rest) = clock(inner[at + 1..].trim())?;
    rest.trim().is_empty().then_some((time, closed, s[..at].trim_end()))
}

/// Markdown without its bold, italic, underline and marking.  A star with a space after it begins a list, and stays.
fn unmarked(text: &str) -> String {
    let text = text.replace("**", "").replace("==", "").replace("<u>", "").replace("</u>", "");
    let next = |i: usize| text[i + 1..].chars().next().is_some_and(|c| !c.is_whitespace());
    let before = |i: usize| text[..i].chars().next_back().is_some_and(|c| !c.is_whitespace());
    text.char_indices().filter(|&(i, c)| c != '*' || !(next(i) || before(i))).map(|(_, c)| c).collect()
}

/// Whether this could be what somebody is called: "Kari", "Speaker 2", "I", "Kari Nordmann (intervjuer)".
fn is_name(s: &str) -> bool {
    s.chars().count() <= 40 && s.split_whitespace().count() <= 5 && s.starts_with(|c: char| c.is_uppercase() || c.is_ascii_digit()) && s.chars().any(char::is_alphabetic)
        && !s.contains(['?', '!', ',', ';', '"', '«', '“']) && !s.ends_with('.')
}
/// "Kari: text", or a cell of a table with the name in it.
fn named(s: &str) -> Option<(&str, &str)> {
    let (name, text) = s.split_once('\t').or_else(|| s.split_once(':'))?;
    let name = name.trim().trim_end_matches(':');
    (is_name(name) && !text.starts_with("//")).then_some((name, text.trim()))
}

/// What a line has beside its text.  `bare` says whether a time without brackets is one, and
/// `known` how often each name comes before a colon.  With `talk`, one that comes once is a name too.
fn line(s: &str, bare: bool, known: &HashMap<String, usize>, talk: bool) -> Line {
    let mut l = Line::default();
    let mut rest = s.trim();
    let time = |rest: &mut &str, l: &mut Line| if let Some((a, z, open, r)) = first_time(rest) { if open || bare || r.is_empty() { (l.start, l.end, *rest) = (Some(a), z, r) } };
    time(&mut rest, &mut l);
    // "Kari 0:03", "Kari [0:03]" and "[0:03] Kari" over what is said.
    if let Some((t, _, name)) = last_time(rest).filter(|(_, _, name)| is_name(name.trim_end_matches(':')) && l.start.is_none()) {
        return Line { start: Some(t), who: Some(name.trim_end_matches(':').to_string()), ..l };
    }
    if let Some((t, true, before)) = last_time(rest) { l.end = Some(t); rest = before }
    if let Some((name, text)) = named(rest) {
        let loud = name.chars().filter(|c| c.is_alphabetic()).count() > 1 && !name.chars().any(char::is_lowercase);
        if s.contains('\t') || loud || talk || l.start.is_some() || l.end.is_some() || known.get(name).is_some_and(|n| *n > 1) || first_time(text).is_some_and(|t| t.2) {
            (l.who, rest) = (Some(name.to_string()), text);
            if l.start.is_none() { time(&mut rest, &mut l) }
        }
    }
    l.text = rest.to_string();
    l
}

/// Read a transcript from its text, a paragraph a line.  With `wrapped`, lines may have been broken to fit
/// a page, and an empty one is between paragraphs.  Also says whether there were any times in it.
pub fn read(text: &str, wrapped: bool) -> Option<(Doc, bool)> {
    let text = if text.contains("**") { unmarked(text) } else { text.to_string() };
    let mut lines: Vec<&str> = text.lines().map(|l| l.trim_matches([' ', '\r', '\u{a0}'])).collect();
    if lines.first().is_some_and(|l| l.starts_with("# ")) { lines.remove(0); }
    let full = lines.iter().filter(|l| !l.is_empty()).count();
    // One time at the start of a line may be about anything ("10:30 we met"); many are a transcript's.
    let bare = lines.iter().filter(|l| first_time(l).is_some_and(|t| !t.2)).count() * 4 >= full;
    let mut known: HashMap<String, usize> = HashMap::new();
    for l in &lines { let l = first_time(l).map_or(*l, |t| t.3); if let Some((name, _)) = named(l) { *known.entry(name.to_string()).or_default() += 1 } }
    let blank = wrapped && lines.iter().any(|l| l.is_empty());
    // Where nearly every paragraph begins with a name, and somebody comes back, people are talking.
    let begins = |i: usize| !lines[i].is_empty() && (!blank || i == 0 || lines[i - 1].is_empty());
    let paragraphs: Vec<&str> = (0..lines.len()).filter(|&i| begins(i)).map(|i| lines[i]).collect();
    let with_name = paragraphs.iter().filter(|l| named(first_time(l).map_or(l, |t| t.3)).is_some()).count();
    let talk = known.values().any(|n| *n > 1) && with_name * 4 >= paragraphs.len() * 3;

    let mut all: Vec<Line> = Vec::new();
    // A name or a time that stands alone is about what comes after it.
    let (mut over, mut who, mut open) = (Line::default(), None, false);
    for s in lines {
        if s.is_empty() { open = false; continue }
        // Not before the first of them has spoken: a date and a place may stand on top.
        let l = line(s, bare, &known, talk && who.is_some());
        let plain = l.who.is_none() && l.start.is_none();
        if l.text.is_empty() {
            if l.who.is_some() { over.who = l.who }
            if l.start.is_some() { (over.start, over.end) = (l.start, l.end) }
            open = false;
            continue;
        }
        if let Some(last) = all.last_mut().filter(|_| plain && blank && open && over == Line::default()) { last.text.push(' '); last.text.push_str(&l.text); last.end = l.end; continue }
        let head = std::mem::take(&mut over);
        who = l.who.or(head.who).or(who);
        all.push(Line { start: l.start.or(head.start), end: l.end.or(head.end), who: who.clone(), text: l.text });
        open = true;
    }

    // A time before the one ahead of it was no time.
    let mut last = 0.0;
    for l in &mut all {
        l.start = l.start.filter(|t| *t >= last);
        last = l.start.unwrap_or(last);
        l.end = l.end.filter(|t| *t >= last);
        last = l.end.unwrap_or(last);
    }
    let timed = all.iter().any(|l| l.start.is_some() || l.end.is_some());
    let long = |l: &Line| l.text.chars().count() as f64 / PACE;
    let mut doc = Doc::default();
    let (mut at, mut i) = (0.0_f64, 0);
    while i < all.len() {
        // Paragraphs up to the next time there is share what lies between.
        let from = all[i].start.unwrap_or(at);
        let n = (i..all.len()).find(|&k| all[k].end.is_some() || all.get(k + 1).is_none_or(|l| l.start.is_some())).unwrap_or(all.len() - 1);
        let takes: f64 = all[i..=n].iter().map(&long).sum();
        // What is said before a silence is not said slowly.
        let to = all[n].end.unwrap_or_else(|| all.get(n + 1).and_then(|l| l.start).unwrap_or(f64::MAX).min(from + takes)).max(from);
        at = from;
        for l in &all[i..=n] {
            let end = at + (to - from) * long(l) / takes.max(0.001);
            let speaker = l.who.as_ref().map(|w| doc.speaker_named(w));
            doc.turns.push(Turn::heard(speaker, "", &spread(&l.text, at, end)));
            at = end;
        }
        i = n + 1;
    }
    (!doc.turns.is_empty()).then_some((doc, timed))
}

/// The text of a Word file, a paragraph a line and a tab between the cells of a table.
pub fn word(bytes: &[u8]) -> Option<String> {
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).ok()?;
    let mut xml = String::new();
    zip.by_name("word/document.xml").ok()?.take(MOST).read_to_string(&mut xml).ok()?;
    let (mut out, mut rest, mut rows, mut inside) = (String::new(), xml.as_str(), 0, false);
    while let Some(at) = rest.find('<') {
        if inside { out.push_str(&letters(&rest[..at])) }
        let end = at + rest[at..].find('>')?;
        let tag = &rest[at + 1..end];
        inside = false;
        match tag.split([' ', '/']).next().filter(|t| !t.is_empty()).unwrap_or(tag) {
            "w:t" => inside = !tag.ends_with('/'),
            "w:tab" => out.push('\t'),
            "w:br" | "w:cr" => out.push(if rows > 0 { ' ' } else { '\n' }),
            "w:tr" => rows += 1,
            "/w:tr" => { rows -= 1; out.truncate(out.trim_end().len()); out.push('\n') }
            "/w:tc" => { out.truncate(out.trim_end_matches(' ').len()); out.push('\t') }
            "/w:p" => out.push(if rows > 0 { ' ' } else { '\n' }),
            _ => {}
        }
        rest = &rest[end + 1..];
    }
    Some(out)
}
fn letters(s: &str) -> String {
    let (mut out, mut rest) = (String::new(), s);
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        let Some(end) = rest[at..].find(';').map(|e| at + e) else { break };
        let code = &rest[at + 1..end];
        let c = match code { "amp" => Some('&'), "lt" => Some('<'), "gt" => Some('>'), "quot" => Some('"'), "apos" => Some('\''),
            _ => code.strip_prefix("#x").map(|h| u32::from_str_radix(h, 16)).or_else(|| code.strip_prefix('#').map(str::parse)).and_then(Result::ok).and_then(char::from_u32) };
        out.extend(c);
        rest = &rest[end + 1..];
    }
    out + rest
}

/// What Whisper and the programs around it write as JSON.
pub fn whisper(bytes: &[u8]) -> Option<Doc> {
    #[derive(Deserialize)]
    struct Said { #[serde(default)] segments: Vec<Segment>, #[serde(default)] transcription: Vec<Cpp> }
    #[derive(Deserialize)]
    struct Segment { start: f64, end: f64, text: String, speaker: Option<String>, #[serde(default)] words: Vec<Spoken> }
    #[derive(Deserialize)]
    struct Spoken { word: String, start: Option<f64>, end: Option<f64>, #[serde(alias = "score")] probability: Option<f32>, speaker: Option<String> }
    /// whisper.cpp counts in thousandths.
    #[derive(Deserialize)]
    struct Cpp { offsets: Offsets, text: String }
    #[derive(Deserialize)]
    struct Offsets { from: f64, to: f64 }
    let said: Said = serde_json::from_slice(bytes).ok()?;
    let mut doc = Doc::default();
    let segments = said.segments.into_iter().chain(said.transcription.into_iter().map(|c| Segment { start: c.offsets.from / 1000.0, end: c.offsets.to / 1000.0, text: c.text, speaker: None, words: Vec::new() }));
    let mut open: Option<(Option<usize>, Vec<(String, f64, f64, f32)>)> = None;
    for s in segments.filter(|s| s.start.is_finite() && s.end.is_finite()) {
        let who = s.speaker.or_else(|| s.words.iter().find_map(|w| w.speaker.clone())).map(|w| doc.speaker_named(&w));
        let mut at = s.start;
        let words: Vec<_> = if s.words.is_empty() { spread(&s.text, s.start, s.end.max(s.start)) } else { s.words.iter().map(|w| {
            // A number may have no time of its own.
            let from = w.start.unwrap_or(at).max(at);
            at = w.end.unwrap_or(from).max(from);
            (w.word.trim().to_string(), from, at, w.probability.unwrap_or(UNKNOWN))
        }).filter(|w| !w.0.is_empty()).collect() };
        if words.is_empty() { continue }
        match &mut open {
            Some((w, all)) if *w == who && super::goes_on(all, s.start) => all.extend(words),
            _ => if let Some((w, all)) = open.replace((who, words)) { doc.turns.push(Turn::heard(w, "", &all)) },
        }
    }
    if let Some((w, all)) = open { doc.turns.push(Turn::heard(w, "", &all)) }
    (!doc.turns.is_empty()).then_some(doc)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::export::{write, To};

    /// Each turn as "who start text".
    fn turns(d: &Doc) -> Vec<String> { d.turns.iter().map(|t| format!("{} {:.0} {}", t.speaker.map_or("-", |s| &d.speakers[s].name), t.starts(), t.text)).collect() }
    fn text(s: &str) -> Vec<String> { turns(&read(s, true).unwrap().0) }

    #[test]
    fn what_ravn_writes_ravn_reads() {
        let mut d = Doc::default();
        for (who, at, said) in [("Kari", 1.0, "Hei: hva heter du?"), ("Ola Li", 3.0, "Ola. Og <du> & dere?"), ("Kari", 3725.0, "Kl. 10:30 var vi der, blåbær og alt.")] {
            let s = d.speaker_named(who);
            d.turns.push(Turn::heard(Some(s), "", &spread(said, at, at + 1.5)));
        }
        d.style(5, 24, Some(crate::look::Style::Italic), 0);
        d.style(8, 12, Some(crate::look::Style::Yellow), 0);
        for to in [To::Text, To::Markdown, To::Word, To::Nvivo, To::Maxqda, To::NvivoMac] {
            let bytes = write(&d, to, "Intervju med Ola", true, Default::default());
            let (back, timed) = if to.extension() == "docx" { read(&word(&bytes).unwrap(), false) } else { read(std::str::from_utf8(&bytes).unwrap(), true) }.unwrap();
            let mut got = turns(&back);
            if to == To::Word { assert!(got.remove(0).contains("Intervju med Ola")) }
            let who = |d: &Doc| d.turns.iter().rev().take(3).map(|t| (t.speaker.map(|s| d.speakers[s].name.clone()), t.text.clone())).collect::<Vec<_>>();
            assert_eq!(who(&back), who(&d), "{to:?}");
            if to == To::NvivoMac { assert!(!timed); continue }
            assert!(timed);
            // MAXQDA is told when a turn ends, and not when it starts.
            if to != To::Maxqda { assert_eq!(got.iter().map(|t| t.split(' ').find_map(|n| n.parse::<f64>().ok())).collect::<Vec<_>>(), [Some(1.0), Some(3.0), Some(3725.0)], "{to:?}") }
        }
    }

    #[test]
    fn the_layouts_of_others_are_read() {
        assert_eq!(text("Kari Nordmann   0:03\nHei på deg.\n\nOla   1:02:03\nHei.\nOg hei igjen."), ["Kari Nordmann 3 Hei på deg.", "Ola 3723 Hei. Og hei igjen."]);
        assert_eq!(text("[00:00:05] I: Hva mener du?\n[00:00:09] P1: Vet ikke."), ["I 5 Hva mener du?", "P1 9 Vet ikke."]);
        assert_eq!(text("I: Ja? #00:00:04-2#\nB: Nei. #00:00:09-0#"), ["I 0 Ja?", "B 4 Nei."]);
        assert_eq!(text("00:01 - 00:03 Hei du\n00:04 - 00:06 Hallo"), ["- 1 Hei du", "- 4 Hallo"]);
        assert_eq!(text("[0:01]\nHei\n[0:05]\nHallo"), ["- 1 Hei", "- 5 Hallo"]);
        assert_eq!(text("INTERVJUER: Hei\nOLA: Hallo"), ["INTERVJUER 0 Hei", "OLA 0 Hallo"]);
    }

    #[test]
    fn who_speaks_once_in_a_conversation_is_somebody_too() {
        assert_eq!(text("Kari: Vi møttes i fjor.\nOla: Ja.\nKari: Det var kaldt."), ["Kari 0 Vi møttes i fjor.", "Ola 1 Ja.", "Kari 1 Det var kaldt."]);
        // Lines broken to fit a page, with a date on top.
        let named: Vec<_> = read("Dato: 3. mai\n\nKari: Vi møttes\ni fjor.\n\nOla: Ja.\n\nKari: Det var\nkaldt.", true).unwrap().0.turns.iter().map(|t| (t.speaker, t.text.clone())).collect();
        assert_eq!(named, [(None, "Dato: 3. mai".into()), (Some(0), "Vi møttes i fjor.".into()), (Some(1), "Ja.".into()), (Some(0), "Det var kaldt.".into())]);
        // Here most of it is not said by anybody.
        assert_eq!(text("Kari: Hei.\nVi gikk ut.\nHusk: ta med kaffe.\nDet regnet.\nKari: Kom.").iter().filter(|t| t.starts_with("Husk")).count(), 0);
    }

    #[test]
    fn plain_text_is_left_as_it_is() {
        let s = "Vi møttes 10:30 på torget.\nHusk: ta med kaffe.\nDet var alt: ingenting mer.\n10:45 gikk vi hjem.\nSe https://eksempel.no";
        let (d, timed) = read(s, true).unwrap();
        assert_eq!((d.text().as_str(), timed, d.speakers.len()), (s, false, 0));
        assert_eq!(read("en linje som er\nbrutt av\n\nog en ny", true).unwrap().0.text(), "en linje som er brutt av\nog en ny");
        assert!(read(" \n\n", true).is_none() && word(b"PK").is_none() && whisper(b"{}").is_none() && whisper(b"[1]").is_none());
        for odd in ["0:", ":", "[", "#", "0:0", "[0:01", "0:01-", "\t\t", "æ:", "(1:02)", "1:02:03:04", "999:59 å", "…0:03"] { let _ = read(odd, true); let _ = read(&format!("{odd}\n{odd}"), false); }
    }

    #[test]
    fn whisper_gives_its_words_with_how_sure_it_was() {
        let d = whisper(r#"{"text":"x","language":"no","segments":[{"id":0,"start":1.0,"end":2.0,"text":" Hei du","speaker":"SPEAKER_00","words":[{"word":" Hei","start":1.0,"end":1.4,"probability":0.3},{"word":" 3","score":0.9}]},{"start":9,"end":10,"text":" Ja"}]}"#.as_bytes()).unwrap();
        assert_eq!(turns(&d), ["SPEAKER_00 1 Hei 3", "- 9 Ja"]);
        assert_eq!((d.turns[0].words[0].sure, d.turns[1].words[0].sure), (0.3, UNKNOWN));
        assert_eq!(whisper(br#"{"transcription":[{"offsets":{"from":1500,"to":2500},"text":" Hei"}]}"#).unwrap().turns[0].starts(), 1.5);
    }
}
