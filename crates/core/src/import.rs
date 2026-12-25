//! Transcripts made somewhere else, to go on with: subtitles here, and text in [`written`].

mod written;

use crate::{doc::UNKNOWN, project::MEDIA, saver::{free, Saver}, Doc, Project, Turn};
use std::path::Path;

/// A cue belongs to the turn before it when the same person goes on within this time, in seconds.
const NEAR: f64 = 2.0;
/// A turn is ended at a sentence after this long.
const LONG: f64 = 45.0;

/// Read subtitles.  `None`: there are none in it.
pub fn subtitles(bytes: &[u8]) -> Option<Doc> {
    let text = decode(bytes);
    let mut doc = Doc::default();
    let mut open: Option<(Option<usize>, u8, Vec<(String, f64, f64, f32)>)> = None;
    let mut lines = text.lines().map(str::trim).peekable();
    while let Some(line) = lines.next() {
        let Some((start, end)) = times(line) else { continue };
        let mut said = Vec::new();
        // The next cue may come without the empty line before it that it should have.
        while let Some(l) = lines.next_if(|l| !l.is_empty() && times(l).is_none()) { said.push(l) }
        if lines.peek().is_some_and(|l| times(l).is_some()) && said.last().is_some_and(|l| l.chars().all(|c| c.is_ascii_digit())) { said.pop(); }
        let (said, an) = spot(said.join(" "), line);
        let (who, said) = voice(&said);
        let speaker = who.map(|w| doc.speaker_named(&w));
        let words = spread(&said, start, end.max(start));
        if words.is_empty() { continue }
        match &mut open {
            Some((s, a, all)) if *s == speaker && *a == an && goes_on(all, start) => all.extend(words),
            _ => { if let Some((s, a, all)) = open.replace((speaker, an, words)) { doc.turns.push(Turn { spot: a, ..Turn::heard(s, "", &all) }) } }
        }
    }
    if let Some((s, a, all)) = open { doc.turns.push(Turn { spot: a, ..Turn::heard(s, "", &all) }) }
    (!doc.turns.is_empty()).then_some(doc)
}

/// The kinds of file a transcript is read from, by the ends of their names.
pub const KINDS: &[&str] = &["srt", "vtt", "docx", "txt", "md", "json"];

/// Whether a file is one to import, and not a recording or a transcript of Ravn's.
pub fn is(path: &Path) -> bool { path.extension().is_some_and(|e| KINDS.iter().any(|k| e.eq_ignore_ascii_case(k))) }

/// Whether it is text of a kind Ravn cannot read, so that it can say so.
pub fn is_other_text(path: &Path) -> bool { path.extension().is_some_and(|e| ["doc", "odt", "rtf", "pdf", "pages", "html", "htm"].iter().any(|k| e.eq_ignore_ascii_case(k))) }

/// A transcript from a file made elsewhere, with the recording that lies beside it, if there is one.
/// It is saved beside the file, and never over a transcript that is there.
pub fn beside(path: &Path) -> Option<(Project, Saver)> {
    let bytes = std::fs::read(path).ok()?;
    let kind = path.extension()?.to_str()?.to_lowercase();
    let (doc, timed) = match kind.as_str() {
        "docx" => written::read(&written::word(&bytes)?, false)?,
        "json" => (written::whisper(&bytes)?, true),
        _ => match subtitles(&bytes) { Some(doc) => (doc, true), None if kind == "txt" || kind == "md" => written::read(&decode(&bytes), true)?, None => return None },
    };
    let recording = MEDIA.iter().flat_map(|e| [path.with_extension(e), path.with_extension(e.to_uppercase())]).find(|p| p.exists());
    let end = doc.turns.last().map_or(0.0, Turn::ends);
    let mut project = Project::new(&recording.unwrap_or_default(), end);
    (project.heard, project.finished, project.untimed, project.doc) = (end, true, !timed, doc);
    let plain = path.with_extension("ravn");
    let mut saver = Saver::first(if plain.exists() { free(&plain) } else { plain });
    saver.changed();
    Some((project, saver))
}

fn goes_on(all: &[(String, f64, f64, f32)], next: f64) -> bool {
    let (first, last) = (&all[0], &all[all.len() - 1]);
    // Subtitles without names or full stops are ended somewhere too: one turn of ten hours is slow to write in.
    let long = last.2 - first.1;
    next - last.2 < NEAR && long < 2.0 * LONG && !(last.0.ends_with(['.', '?', '!', '…']) && long > LONG)
}

/// Old subtitles are often not UTF-8: then they are Windows' Latin letters, or UTF-16 with its mark.
fn decode(bytes: &[u8]) -> String {
    let wide = |of: fn([u8; 2]) -> u16| String::from_utf16_lossy(&bytes[2..].chunks_exact(2).map(|c| of([c[0], c[1]])).collect::<Vec<_>>());
    match bytes {
        [0xFF, 0xFE, ..] => wide(u16::from_le_bytes),
        [0xFE, 0xFF, ..] => wide(u16::from_be_bytes),
        _ => std::str::from_utf8(bytes).map(|s| s.trim_start_matches('\u{feff}').to_string()).unwrap_or_else(|_| bytes.iter().map(|&b| match b {
            0x85 => '…', 0x91 => '‘', 0x92 => '’', 0x93 => '“', 0x94 => '”', 0x96 => '–', 0x97 => '—', 0x80 => '€', b => b as char,
        }).collect()),
    }
}

/// "00:01:02,500 --> 00:01:04.000 line:90%"
fn times(line: &str) -> Option<(f64, f64)> {
    let (a, b) = line.split_once("-->")?;
    Some((time(a.trim())?, time(b.split_whitespace().next()?)?))
}
fn time(s: &str) -> Option<f64> {
    let s = s.replace(',', ".");
    let parts: Vec<&str> = s.split(':').collect();
    if !(2..=3).contains(&parts.len()) { return None }
    parts.iter().try_fold(0.0, |all, p| Some(all * 60.0 + p.parse::<f64>().ok().filter(|n| n.is_finite() && *n >= 0.0)?))
}

/// Where a subtitle stands ([`Turn::spot`]), from `{\an8}` in it or from what comes after its times; and what is said, without `{\…}`.
fn spot(mut said: String, times: &str) -> (String, u8) {
    let mut an = 0;
    while let Some((at, end)) = said.find("{\\").and_then(|a| Some((a, a + said[a..].find('}')?))) {
        let n = said[at..end].split("\\an").nth(1).and_then(|n| n.chars().next()?.to_digit(10)).unwrap_or(0);
        if an == 0 { an = n as u8 }
        said.replace_range(at..=end, "");
    }
    if an == 0 {
        let (mut across, mut up) = (1, 0);
        for set in times.split_whitespace() {
            match set.split_once(':') {
                Some(("align", "start" | "left")) => across = 0,
                Some(("align", "end" | "right")) => across = 2,
                Some(("line", at)) => {
                    let at = at.split(',').next().unwrap_or_default();
                    // Lines counted from above, or from below when they are less than nothing; or a part of the height.
                    up = match (at.strip_suffix('%').and_then(|p| p.parse::<f64>().ok()), at.parse::<f64>()) {
                        (Some(part), _) if part < 33.0 => 2,
                        (Some(part), _) if part < 67.0 => 1,
                        (None, Ok(line)) if (0.0..5.0).contains(&line) => 2,
                        _ => 0,
                    };
                }
                _ => {}
            }
        }
        an = up * 3 + across + 1;
    }
    (said, if an == 2 { 0 } else { an })
}

/// Who speaks, when it says so (`<v Kari>`, or "KARI:" as subtitlers write it), and the text without its tags.
fn voice(said: &str) -> (Option<String>, String) {
    let (mut plain, mut who, mut rest) = (String::new(), None, said);
    while let Some(at) = rest.find('<') {
        let Some(end) = rest[at..].find('>') else { break };
        let tag = &rest[at + 1..at + end];
        // "3 < 5" is no tag.
        if !tag.starts_with(|c: char| c.is_ascii_alphabetic() || c == '/') && time(tag).is_none() { plain.push_str(&rest[..=at]); rest = &rest[at + 1..]; continue }
        plain.push_str(&rest[..at]);
        if let Some((kind, name)) = tag.split_once(' ') { if kind == "v" || kind.starts_with("v.") { who = who.or(Some(unescape(name.trim()))) } }
        rest = &rest[at + end + 1..];
    }
    plain.push_str(rest);
    let plain = unescape(&plain).split_whitespace().collect::<Vec<_>>().join(" ");
    if who.is_none() {
        if let Some((name, text)) = plain.split_once(": ") {
            if name.chars().count() < 30 && name.chars().any(char::is_alphabetic) && !name.chars().any(char::is_lowercase) { return (Some(name.to_string()), text.to_string()) }
        }
    }
    (who.filter(|w| !w.is_empty()), plain)
}
fn unescape(s: &str) -> String { s.replace("&lt;", "<").replace("&gt;", ">").replace("&nbsp;", " ").replace("&lrm;", "").replace("&rlm;", "").replace("&amp;", "&") }

/// The words of a cue share its time by how long they are.
fn spread(said: &str, start: f64, end: f64) -> Vec<(String, f64, f64, f32)> {
    let words: Vec<&str> = said.split_whitespace().collect();
    let all: usize = words.iter().map(|w| w.chars().count() + 1).sum();
    let mut at = 0;
    words.iter().map(|w| {
        let from = start + (end - start) * at as f64 / all as f64;
        at += w.chars().count() + 1;
        (w.to_string(), from, start + (end - start) * at as f64 / all as f64, UNKNOWN)
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::export::{write, To};

    #[test]
    fn subtitles_become_turns_with_times_and_names() {
        let d = subtitles("1\n00:00:01,000 --> 00:00:03,000\n<i>Hei</i> på\ndeg &amp; dine\n\n2\n00:00:03,500 --> 00:00:04,500\nda.\n\n3\n00:00:20,000 --> 00:00:21,000\nKARI: Ja, 3 < 5\n".as_bytes()).unwrap();
        assert_eq!(d.text(), "Hei på deg & dine da.\nJa, 3 < 5");
        assert_eq!((d.turns[0].starts(), d.turns[0].ends(), d.turns[1].starts()), (1.0, 4.5, 20.0));
        assert_eq!((d.turns[0].speaker, d.turns[1].speaker, d.speakers[0].name.as_str()), (None, Some(0), "KARI"));
    }

    #[test]
    fn what_ravn_writes_ravn_reads() {
        let mut d = Doc::default();
        for (who, at) in [("Kari & co", 0.5), ("Ola", 61.0)] { let s = d.speaker_named(who); d.turns.push(Turn::heard(Some(s), "", &[("Blåbær,".into(), at, at + 0.4, 1.0), ("<ja>".into(), at + 0.4, at + 1.5, 1.0)])) }
        let back = subtitles(&write(&d, To::Atlas, "", true, Default::default())).unwrap();
        assert_eq!(back.text(), d.text());
        assert_eq!(back.speakers.iter().map(|s| s.name.as_str()).collect::<Vec<_>>(), ["Kari & co", "Ola"]);
        assert_eq!(back.turns[1].starts(), 61.0);
    }

    #[test]
    fn places_on_the_picture_go_out_and_come_back() {
        let mut d = Doc::default();
        for an in 0..=9 { d.turns.push(Turn { spot: if an == 2 { 0 } else { an }, ..Turn::heard(None, "", &[("Ja.".into(), an as f64 * 20.0 + 1.0, an as f64 * 20.0 + 3.0, 1.0)]) }) }
        for to in [To::Srt, To::Vtt] {
            let file = write(&d, to, "", true, Default::default());
            let back = subtitles(&file).unwrap();
            assert_eq!(back.turns.iter().map(|t| (t.spot, t.text.as_str())).collect::<Vec<_>>(), d.turns.iter().map(|t| (t.spot, "Ja.")).collect::<Vec<_>>(), "{}", String::from_utf8_lossy(&file));
        }
        let both = subtitles("1\n00:00:01,000 --> 00:00:02,000\n{\\an8}Oppe\n\n2\n00:00:02,000 --> 00:00:03,000\nog nede {ja}\n".as_bytes()).unwrap();
        assert_eq!(both.turns.iter().map(|t| (t.spot, t.text.as_str())).collect::<Vec<_>>(), [(8, "Oppe"), (0, "og nede {ja}")]);
    }

    #[test]
    fn old_and_careless_files_are_read_and_others_refused() {
        assert_eq!(subtitles(b"1\r\n00:00:01,000 --> 00:00:02,000\r\nBl\xE5b\xE6r\r\n2\r\n00:00:02,000 --> 00:00:03,000\r\nog r\xF8mme").unwrap().text(), "Blåbær og rømme");
        assert_eq!(subtitles("WEBVTT\n\nNOTE hello\n\n01:02.5 --> 01:03.5 align:start\nJa".as_bytes()).unwrap().turns[0].starts(), 62.5);
        let wide: Vec<u8> = [0xFF, 0xFE].into_iter().chain("00:01.0 --> 00:02.0\nÅ".encode_utf16().flat_map(u16::to_le_bytes)).collect();
        assert_eq!(subtitles(&wide).unwrap().text(), "Å");
        for other in [&b""[..], b"hei", b"a --> b\nx", &[0xFF, 0xFE], &[0xFF, 0xFE, 0x41]] { assert!(subtitles(other).is_none()) }
    }

    #[test]
    fn less_than_and_more_than_are_not_tags() {
        let d = subtitles("1\n00:00:01,000 --> 00:00:03,000\nvi er <3 av dem og 5 er > enn 4 <00:00:02.000><i>ja</i>\n".as_bytes()).unwrap();
        assert_eq!(d.text(), "vi er <3 av dem og 5 er > enn 4 ja");
    }
}
