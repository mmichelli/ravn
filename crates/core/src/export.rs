//! The transcript in the shapes other programs read.

use crate::{look::{Dress, Font, Style}, clock, words::t as said, Doc, Project, Turn};
use std::io::Write;

/// Where the text is going.  Programs want the same things in different places, so this is asked,
/// and not for a pattern of time stamps (docs/product/jobs.md).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum To { Word, Nvivo, NvivoMac, Maxqda, Atlas, Srt, Vtt, Text, Markdown }

impl To {
    pub const ALL: [To; 9] = [To::Word, To::Srt, To::Vtt, To::Nvivo, To::NvivoMac, To::Maxqda, To::Atlas, To::Text, To::Markdown];
    pub fn extension(self) -> &'static str {
        match self { To::Word | To::Nvivo | To::Maxqda => "docx", To::NvivoMac | To::Text => "txt", To::Markdown => "md", To::Srt => "srt", To::Vtt | To::Atlas => "vtt" }
    }
    /// Whether it is no use, or misleading, without the times.
    pub fn needs_times(self) -> bool { !matches!(self, To::Word | To::Text | To::Markdown | To::NvivoMac) }
    /// The name, and what is in it.
    pub fn says(self) -> (&'static str, &'static str) {
        match self {
            To::Word => ("Word", "Names and times above each turn"),
            To::Srt => ("Subtitles", "At most two lines at a time, for video players and editors"),
            To::Vtt => ("Subtitles for the web", "With the speakers' names in it"),
            To::Nvivo => ("NVivo on Windows", "A table with time, speaker and text"),
            To::NvivoMac => ("NVivo on Mac", "Plain text, with each name before what is said"),
            To::Maxqda => ("MAXQDA", "Word file, with the time after each turn"),
            To::Atlas => ("ATLAS.ti", "Whole turns, with names and times"),
            To::Text => ("Plain text", "Names, times and text"),
            To::Markdown => ("Markdown", "For Obsidian and other notes"),
        }
    }
}

fn name<'a>(doc: &'a Doc, turn: &Turn) -> &'a str { turn.speaker.and_then(|s| doc.speakers.get(s)).map_or("", |s| s.name.as_str()) }

/// The transcript as a file.  Times that are only guesses never leave Ravn: somebody would quote them.
pub fn export(p: &Project, to: To, title: &str) -> Result<Vec<u8>, String> {
    if p.untimed && to.needs_times() { return Err(said("This needs the time of each word. Find the times first.")) }
    Ok(write(&p.doc, to, title, !p.untimed, p.dress))
}

/// Letters that look the same: the text, and its styles as bits.
type Run = (String, u8);
fn bit(s: Style) -> u8 { 1 << s as u8 }
/// How each letter of a turn looks.
fn bits(t: &Turn) -> Vec<u8> {
    let mut all = vec![0; t.len()];
    for l in &t.looks { for b in &mut all[l.at..l.at + l.len] { *b |= bit(l.style) } }
    all
}
fn add(runs: &mut Vec<Run>, c: char, b: u8) { match runs.last_mut() { Some(r) if r.1 == b => r.0.push(c), _ => runs.push((c.into(), b)) } }
fn runs(t: &Turn) -> Vec<Run> {
    if t.looks.is_empty() { return vec![(t.text.clone(), 0)] }
    t.text.chars().zip(bits(t)).fold(Vec::new(), |mut all, (c, b)| { add(&mut all, c, b); all })
}
/// Runs between marks.  A mark stands at a letter and not at a space, where Markdown would not see it.
fn marked(runs: &[Run], marks: &[(Style, &str, &str)], safe: impl Fn(&str) -> String) -> String {
    let (mut out, mut open, mut gap) = (String::new(), Vec::<usize>::new(), String::new());
    for (text, b) in runs.iter().chain([&(String::new(), 0)]) {
        let body = text.trim_start();
        // A run of only spaces goes along with what is around it.
        if body.is_empty() && !text.is_empty() { gap.push_str(text); continue }
        let want = |i: usize| b & bit(marks[i].0) != 0;
        // Marks close in the order they were opened, so what was opened after one that ends is opened again.
        if let Some(n) = open.iter().position(|&i| !want(i)) { for i in open.split_off(n).into_iter().rev() { out.push_str(marks[i].2) } }
        out.push_str(&std::mem::take(&mut gap));
        out.push_str(&text[..text.len() - body.len()]);
        for i in (0..marks.len()).filter(|&i| want(i)) { if !open.contains(&i) { out.push_str(marks[i].1); open.push(i) } }
        let end = body.trim_end();
        out.push_str(&safe(end));
        gap.push_str(&body[end.len()..]);
    }
    out + &gap
}
const TAGS: [(Style, &str, &str); 3] = [(Style::Bold, "<b>", "</b>"), (Style::Italic, "<i>", "</i>"), (Style::Underline, "<u>", "</u>")];
const MARKDOWN: [(Style, &str, &str); 6] = [(Style::Yellow, "==", "=="), (Style::Green, "==", "=="), (Style::Blue, "==", "=="), (Style::Underline, "<u>", "</u>"), (Style::Bold, "**", "**"), (Style::Italic, "*", "*")];

pub(crate) fn write(doc: &Doc, to: To, title: &str, timed: bool, dress: Dress) -> Vec<u8> {
    let turns = || doc.turns.iter().filter(|t| !t.text.trim().is_empty());
    let head = |t: &Turn| [name(doc, t), &if timed { format!("[{}]", clock(t.starts())) } else { String::new() }].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" ");
    let named = |t: &Turn| match name(doc, t) { "" => t.text.clone(), n => format!("{n}: {}", t.text) };
    let voice = |who: &str| if who.is_empty() { String::new() } else { format!("<v {}>", safe(who)) };
    match to {
        To::Text => turns().map(|t| format!("{}\n{}\n\n", head(t), t.text)).collect::<String>().into_bytes(),
        To::NvivoMac => turns().map(|t| format!("{}\n", named(t))).collect::<String>().into_bytes(),
        To::Markdown => format!("# {title}\n\n{}", turns().map(|t| format!("**{}**  \n{}\n\n", head(t), marked(&runs(t), &MARKDOWN, str::to_string))).collect::<String>()).into_bytes(),
        To::Srt => cues(doc).iter().enumerate().map(|(i, c)| format!("{}\n{} --> {}\n{}{}\n\n", i + 1, stamp(c.start, ','), stamp(c.end, ','), c.an(), c.marked(str::to_string))).collect::<String>().into_bytes(),
        To::Vtt => format!("WEBVTT\n\n{}", cues(doc).iter().map(|c| format!("{} --> {}{}\n{}{}\n\n", stamp(c.start, '.'), stamp(c.end, '.'), c.vtt(), voice(&c.who), c.marked(safe))).collect::<String>()).into_bytes(),
        To::Atlas => format!("WEBVTT\n\n{}", turns().map(|t| format!("{} --> {}\n{}{}\n\n", stamp(t.starts(), '.'), stamp(t.ends().max(t.starts() + 0.001), '.'), voice(name(doc, t)), marked(&runs(t), &TAGS, safe))).collect::<String>()).into_bytes(),
        To::Word => docx(title, &turns().map(|t| para("Speaker", &head(t)) + &styled(&runs(t))).collect::<String>(), dress),
        To::Maxqda => docx("", &turns().map(|t| styled(&[vec![(match name(doc, t) { "" => String::new(), n => format!("{n}: ") }, 0)], runs(t), vec![(format!(" #{}#", stamp(t.ends(), '-').trim_end_matches(char::is_numeric).to_string() + &((t.ends() * 10.0) as u64 % 10).to_string()), 0)]].concat())).collect::<String>(), Dress::default()),
        To::Nvivo => {
            let cell = |runs: &[Run], wide: usize| format!("<w:tc><w:tcPr><w:tcW w:w=\"{wide}\" w:type=\"dxa\"/></w:tcPr>{}</w:tc>", styled(runs));
            let plain = |s: &str| [(s.to_string(), 0)];
            let rows: String = turns().map(|t| format!("<w:tr>{}{}{}</w:tr>", cell(&plain(&stamp(t.starts(), '.')[..10]), 1400), cell(&plain(name(doc, t)), 1800), cell(&runs(t), 6000))).collect();
            docx("", &format!("<w:tbl><w:tblPr><w:tblW w:w=\"9200\" w:type=\"dxa\"/></w:tblPr><w:tblGrid><w:gridCol w:w=\"1400\"/><w:gridCol w:w=\"1800\"/><w:gridCol w:w=\"6000\"/></w:tblGrid>{rows}</w:tbl>{}", para("Normal", "")), Dress::default())
        }
    }
}

/// Some of the text as a quote: who said it and when, a line for each turn.
pub fn quote(p: &Project, from: usize, to: usize) -> String {
    let doc = &p.doc;
    let ((first, a), (last, z)) = (doc.place(from), doc.place(to));
    doc.turns.iter().enumerate().take(last + 1).skip(first).filter_map(|(i, t)| {
        let (a, z) = (if i == first { a } else { 0 }, if i == last { z } else { t.len() });
        let said: String = t.text.chars().skip(a).take(z.saturating_sub(a)).collect();
        // The time of the first word quoted, not of the turn.
        let at = t.words.iter().find(|w| w.at + w.len > a).map_or(t.starts(), |w| w.start);
        let at = if p.untimed { String::new() } else { clock(at) };
        let whose = [name(doc, t), &at].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(", ");
        (!said.trim().is_empty()).then(|| if whose.is_empty() { format!("«{}»", said.trim()) } else { format!("«{}» ({whose})", said.trim()) })
    }).collect::<Vec<_>>().join("\n")
}

fn stamp(seconds: f64, point: char) -> String {
    let ms = (seconds.max(0.0) * 1000.0).round() as u64;
    format!("{:02}:{:02}:{:02}{point}{:03}", ms / 3_600_000, ms / 60_000 % 60, ms / 1000 % 60, ms % 1000)
}

/// One subtitle.
#[derive(Debug, Clone, PartialEq)]
pub struct Cue { pub start: f64, pub end: f64, pub lines: Vec<String>, pub who: String, pub spot: u8,
    /// The same lines with their looks; none when nothing in them is styled.
    runs: Vec<Vec<Run>> }
impl Cue {
    /// As Pango and the other apps' text views read it: `<b>`, `<i>` and `<u>`, and the rest made safe.
    pub fn markup(&self) -> String { self.marked(safe) }
    /// Its place as a VTT file says it; nothing for the usual one.
    fn vtt(&self) -> String {
        if self.spot == 0 { return String::new() }
        let (across, up) = ((self.spot - 1) % 3, (self.spot - 1) / 3);
        ["", " line:45%", " line:5%"][up as usize].to_string() + [" position:5% align:start", "", " position:95% align:end"][across as usize]
    }
    /// The same for an SRT file.
    fn an(&self) -> String { if self.spot == 0 { String::new() } else { format!("{{\\an{}}}", self.spot) } }
    fn marked(&self, safe: impl Fn(&str) -> String) -> String {
        if self.runs.is_empty() { return safe(&self.lines.join("\n")) }
        self.runs.iter().map(|r| marked(r, &TAGS, &safe)).collect::<Vec<_>>().join("\n")
    }
}

/// The usual limits for subtitles: letters in a line, lines at once, seconds on screen.
const LINE: usize = 42;
const LONGEST: f64 = 7.0;
const SHORTEST: f64 = 1.0;
/// A silence this long ends a subtitle.
const PAUSE: f64 = 1.0;

fn safe(s: &str) -> String { s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;") }

/// `words` over at most two lines, as even as they can be; None when they do not fit.
fn lines(words: &[&str]) -> Option<Vec<String>> {
    let whole = words.join(" ");
    let n = |s: &str| s.chars().count();
    if n(&whole) <= LINE { return Some(vec![whole]) }
    // One word longer than a line has to stand as it is.
    if words.len() == 1 { return Some(vec![whole]) }
    (1..words.len()).map(|i| [words[..i].join(" "), words[i..].join(" ")]).filter(|l| l.iter().all(|x| n(x) <= LINE))
        .min_by_key(|l| n(&l[0]).abs_diff(n(&l[1]))).map(|l| l.to_vec())
}

pub fn cues(doc: &Doc) -> Vec<Cue> {
    let mut out: Vec<Cue> = doc.turns.iter().flat_map(|t| of(doc, t)).collect();
    // Time enough to read, without running into the next one.
    for i in 0..out.len() {
        let next = out.get(i + 1).map_or(f64::MAX, |c| c.start);
        let c = &mut out[i];
        c.end = c.end.max(c.start + SHORTEST).min(next.max(c.start + 0.001));
    }
    out
}

/// The subtitle on the picture at a time.
pub fn cue_at(doc: &Doc, time: f64) -> Option<Cue> {
    let mut now = of(doc, &doc.turns[doc.word_at_time(time)?.0]);
    let i = now.iter().rposition(|c| c.start <= time)?;
    let c = now.swap_remove(i);
    (time < c.end.max(c.start + SHORTEST)).then_some(c)
}

/// The subtitles of one turn.
fn of(doc: &Doc, turn: &Turn) -> Vec<Cue> {
    let mut out = Vec::new();
    let who = name(doc, turn).to_string();
    // What was said before the recording begins cannot be shown in it.
    let look = if turn.looks.is_empty() { Vec::new() } else { bits(turn) };
    let places: Vec<usize> = turn.words.iter().filter(|w| w.end > 0.0).map(|w| w.at).collect();
    let words: Vec<(&str, f64, f64)> = turn.words.iter().filter(|w| w.end > 0.0).map(|w| (turn.word(w), w.start, w.end)).collect();
    let mut i = 0;
    while i < words.len() {
        // As many words as fit, then back to the best place to break among them.
        let mut n = 1;
        while i + n < words.len() {
            let text: Vec<&str> = words[i..=i + n].iter().map(|w| w.0).collect();
            let (last, next) = (words[i + n - 1], words[i + n]);
            if lines(&text).is_none() || next.2 - words[i].1 > LONGEST || next.1 - last.2 > PAUSE { break }
            n += 1;
        }
        if i + n < words.len() && words[i + n].1 - words[i + n - 1].2 <= PAUSE {
            let ends = |w: &str, marks: &[char]| w.trim_end_matches(['"', '”', '»', ')']).ends_with(marks);
            let after = |marks: &[char], least: usize| (least.max(1)..=n).rev().find(|&k| ends(words[i + k - 1].0, marks));
            n = after(&['.', '?', '!', '…'], n / 3).or_else(|| after(&[',', ';', ':'], n / 2)).unwrap_or(n);
        }
        let part = &words[i..i + n];
        let text: Vec<&str> = part.iter().map(|w| w.0).collect();
        let lines = lines(&text).unwrap_or_else(|| vec![text.join(" ")]);
        let mut nth = i;
        let runs = if look.is_empty() { Vec::new() } else { lines.iter().map(|l| {
            let mut all = Vec::new();
            for (k, w) in l.split(' ').enumerate() {
                let at = places[nth];
                // A space between two words looks as both of them do.
                if k > 0 { add(&mut all, ' ', look[at] & look[at - 1]) }
                for (j, c) in w.chars().enumerate() { add(&mut all, c, look[at + j]) }
                nth += 1;
            }
            all
        }).collect() };
        out.push(Cue { start: part[0].1, end: part[n - 1].2, lines, who: who.clone(), spot: turn.spot, runs });
        i += n;
    }
    out
}

/// A paragraph of a Word file.  Word refuses a file with a control character in it.
fn para(style: &str, text: &str) -> String { format!("<w:p><w:pPr><w:pStyle w:val=\"{style}\"/></w:pPr>{}</w:p>", run(text, 0)) }
/// What is said, as it is styled.
fn styled(runs: &[Run]) -> String {
    let runs = runs.iter().fold(Vec::<Run>::new(), |mut all, (t, b)| { match all.last_mut() { Some(r) if r.1 == *b => r.0.push_str(t), _ => all.push((t.clone(), *b)) } all });
    format!("<w:p><w:pPr><w:pStyle w:val=\"Normal\"/></w:pPr>{}</w:p>", runs.iter().filter(|r| !r.0.is_empty()).map(|(t, b)| run(t, *b)).collect::<String>())
}
fn run(text: &str, b: u8) -> String {
    let safe = text.chars().filter(|c| !c.is_control()).collect::<String>().replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
    // In the order the format wants them.
    let props: String = [(Style::Bold, "<w:b/>"), (Style::Italic, "<w:i/>"), (Style::Yellow, "<w:highlight w:val=\"yellow\"/>"), (Style::Green, "<w:highlight w:val=\"green\"/>"), (Style::Blue, "<w:highlight w:val=\"cyan\"/>"), (Style::Underline, "<w:u w:val=\"single\"/>")]
        .into_iter().filter(|(s, _)| b & bit(*s) != 0).map(|(_, p)| p).collect();
    let props = if props.is_empty() { props } else { format!("<w:rPr>{props}</w:rPr>") };
    format!("<w:r>{props}<w:t xml:space=\"preserve\">{safe}</w:t></w:r>")
}

fn docx(title: &str, text: &str, dress: Dress) -> Vec<u8> {
    // Paper is read closer than a screen: the usual 17 is 11 points there.  Word counts half points, and lines in 240ths.
    let (size, line) = (dress.size * 22 / 17, dress.apart * 300 / 145);
    let font = match dress.font { Font::Plain => String::new(), f => { let f = if f == Font::Serif { "Georgia" } else { "Courier New" }; format!("<w:rFonts w:ascii=\"{f}\" w:hAnsi=\"{f}\" w:cs=\"{f}\"/>") } };
    let body = if title.is_empty() { text.to_string() } else { para("Title", title) + text };
    const W: &str = "xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\"";
    const X: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n";
    let style = |id: &str, name: &str, para: &str, run: &str| format!("<w:style w:type=\"paragraph\" w:styleId=\"{id}\"{}><w:name w:val=\"{name}\"/><w:pPr>{para}</w:pPr><w:rPr>{run}</w:rPr></w:style>", if id == "Normal" { " w:default=\"1\"" } else { "" });
    let files = [
        ("[Content_Types].xml", format!("{X}<Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\"><Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/><Default Extension=\"xml\" ContentType=\"application/xml\"/><Override PartName=\"/word/document.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml\"/><Override PartName=\"/word/styles.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.wordprocessingml.styles+xml\"/></Types>")),
        ("_rels/.rels", format!("{X}<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\"><Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument\" Target=\"word/document.xml\"/></Relationships>")),
        ("word/_rels/document.xml.rels", format!("{X}<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\"><Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles\" Target=\"styles.xml\"/></Relationships>")),
        ("word/styles.xml", format!("{X}<w:styles {W}>{}{}{}</w:styles>",
            style("Normal", "Normal", &format!("<w:spacing w:after=\"160\" w:line=\"{line}\" w:lineRule=\"auto\"/>"), &format!("{font}<w:sz w:val=\"{size}\"/>")),
            style("Title", "Title", "<w:spacing w:after=\"320\"/>", &format!("{font}<w:b/><w:sz w:val=\"36\"/>")),
            style("Speaker", "Speaker", "<w:keepNext/><w:spacing w:before=\"120\" w:after=\"0\"/>", &format!("{font}<w:b/><w:sz w:val=\"{}\"/>", size - size / 11)))),
        ("word/document.xml", format!("{X}<w:document {W}><w:body>{body}<w:sectPr/></w:body></w:document>")),
    ];
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for (name, text) in files {
        zip.start_file(name, zip::write::SimpleFileOptions::default()).expect("in memory");
        zip.write_all(text.as_bytes()).expect("in memory");
    }
    zip.finish().expect("in memory").into_inner()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Speaker;

    fn doc(text: &str, each: f64) -> Doc {
        let words: Vec<_> = text.split(' ').enumerate().map(|(i, w)| (w.to_string(), i as f64 * each, (i as f64 + 0.9) * each, 1.0)).collect();
        Doc::new(vec![Speaker::from("Kari <3")], vec![Turn::heard(Some(0), "", &words)])
    }

    fn of(d: &Doc) -> Project { let mut p = Project::default(); p.doc = d.clone(); p }

    #[test]
    fn times_that_are_guesses_are_never_passed_on() {
        let mut d = Doc::default();
        (d.speakers, d.turns) = (vec!["Kari".into()], vec![Turn { speaker: Some(0), ..Turn::heard(None, "no", &[("Hei".into(), 61.0, 62.0, 1.0)]) }]);
        let mut p = of(&d);
        p.untimed = true;
        for to in To::ALL {
            match export(&p, to, "t") {
                Ok(b) => assert!(!String::from_utf8_lossy(&b).contains("1:01") && !to.needs_times(), "{to:?}"),
                Err(_) => assert!(to.needs_times(), "{to:?}"),
            }
        }
        assert_eq!(quote(&p, 0, 3), "«Hei» (Kari)");
        assert_eq!(export(&p, To::Text, "t").unwrap(), b"Kari\nHei\n\n");
    }

    #[test]
    fn subtitles_fit_the_screen_and_break_where_a_sentence_does() {
        let text = "This is the first sentence, and it is rather long for a subtitle. Here is the next one. And then it goes on for quite some time without a stop so that it has to be cut somewhere in the middle of it all";
        let c = cues(&doc(text, 0.3));
        assert_eq!(c.iter().flat_map(|c| c.lines.clone()).collect::<Vec<_>>().join(" "), text, "every word once, in order");
        for c in &c {
            assert!(c.lines.len() <= 2 && c.lines.iter().all(|l| l.chars().count() <= LINE), "{c:?}");
            assert!(c.end > c.start && c.end - c.start <= LONGEST, "{c:?}");
        }
        assert!(c.windows(2).all(|p| p[0].end <= p[1].start), "{c:?}");
        assert!(c[0].lines.last().unwrap().ends_with("subtitle."), "{c:?}");
    }

    #[test]
    fn a_subtitle_on_the_picture_is_the_one_in_the_file() {
        let d = doc("This is the first sentence, and it is rather long for a subtitle. Here is the next one. And then it goes on for quite some time", 0.3);
        for c in cues(&d) { for time in [c.start, (c.start + c.end) / 2.0] { assert_eq!(cue_at(&d, time).map(|x| x.lines), Some(c.lines.clone())) } }
        assert_eq!((cue_at(&d, -1.0), cue_at(&d, 1000.0)), (None, None));
    }

    #[test]
    fn a_silence_ends_a_subtitle() {
        let mut d = doc("one two three four", 0.5);
        for w in &mut d.turns[0].words[2..] { w.start += 5.0; w.end += 5.0 }
        assert_eq!(cues(&d).iter().map(|c| c.lines[0].as_str()).collect::<Vec<_>>(), ["one two", "three four"]);
    }

    fn xml(doc: &Doc, to: To) -> String {
        use std::io::Read;
        let mut zip = zip::ZipArchive::new(std::io::Cursor::new(write(doc, to, "Intervju", true, Dress::default()))).unwrap();
        let mut xml = String::new();
        zip.by_name("word/document.xml").unwrap().read_to_string(&mut xml).unwrap();
        xml
    }

    #[test]
    fn each_program_gets_names_and_times_where_it_looks_for_them() {
        let mut d = doc("Hei \"du\" & deg", 1.0);
        for w in &mut d.turns[0].words { w.start += 3700.0; w.end += 3700.0 }
        let out = |to| String::from_utf8(write(&d, to, "Intervju", true, Dress::default())).unwrap();
        assert_eq!(out(To::Text), "Kari <3 [1:01:40]\nHei \"du\" & deg\n\n");
        assert_eq!(out(To::Srt), "1\n01:01:40,000 --> 01:01:43,900\nHei \"du\" & deg\n\n");
        assert_eq!(out(To::Vtt), "WEBVTT\n\n01:01:40.000 --> 01:01:43.900\n<v Kari &lt;3>Hei \"du\" &amp; deg\n\n");
        assert_eq!(out(To::NvivoMac), "Kari <3: Hei \"du\" & deg\n");
        assert!(out(To::Markdown).starts_with("# Intervju\n\n**Kari <3 [1:01:40]**  \n"));
        assert!(xml(&d, To::Maxqda).contains("Kari &lt;3: Hei \"du\" &amp; deg #01:01:43-9#<"));
        let table = xml(&d, To::Nvivo);
        assert!(table.contains(">01:01:40.0<") && table.contains("<w:tbl>"), "{table}");
    }

    #[test]
    fn a_quote_says_who_and_when_its_first_word_was_said() {
        let d = doc("Hei på deg da", 1.0);
        let at = d.turns[0].words[1].start;
        assert_eq!(quote(&of(&d), 4, 10), format!("«på deg» (Kari <3, {})", clock(at)));
        assert_eq!(quote(&of(&d), 4, 4), "");
    }

    #[test]
    fn the_word_file_holds_the_text() {
        let xml = xml(&doc("Blåbær & <fløte>", 1.0), To::Word);
        assert!(xml.contains("Blåbær &amp; &lt;fløte&gt;") && xml.contains("Kari &lt;3 [0:00]"));
    }

    #[test]
    fn styles_go_along_to_what_can_show_them() {
        let mut d = doc("Dette er <helt> riktig sagt", 1.0);
        d.style(6, 15, Some(Style::Bold), 0);
        d.style(9, 22, Some(Style::Italic), 0);
        d.style(0, 5, Some(Style::Green), 0);
        let out = |to| String::from_utf8(write(&d, to, "I", true, Dress::default())).unwrap();
        assert!(out(To::Markdown).ends_with("==Dette== **er *<helt>*** *riktig* sagt\n\n"), "{}", out(To::Markdown));
        assert!(out(To::Srt).contains("Dette <b>er <i><helt></i></b><i> riktig</i> sagt") || out(To::Srt).contains("Dette <b>er <i><helt></i></b> <i>riktig</i> sagt"), "{}", out(To::Srt));
        assert!(out(To::Vtt).contains("<b>er <i>&lt;helt&gt;</i></b>"), "{}", out(To::Vtt));
        assert!(out(To::Text).ends_with("Dette er <helt> riktig sagt\n\n") && out(To::NvivoMac).contains("er <helt> riktig"));
        for to in [To::Word, To::Nvivo, To::Maxqda] {
            let x = xml(&d, to);
            assert!(x.contains("<w:rPr><w:b/><w:i/></w:rPr><w:t xml:space=\"preserve\">&lt;helt&gt;<") && x.contains("<w:highlight w:val=\"green\"/></w:rPr><w:t xml:space=\"preserve\">Dette<"), "{to:?} {x}");
        }
    }

    #[test]
    fn the_word_file_is_set_as_the_transcript_is() {
        use std::io::Read;
        let mut p = of(&doc("Hei", 1.0));
        p.dress = Dress { font: Font::Serif, size: 20, apart: 175 };
        let mut zip = zip::ZipArchive::new(std::io::Cursor::new(export(&p, To::Word, "t").unwrap())).unwrap();
        let mut x = String::new();
        zip.by_name("word/styles.xml").unwrap().read_to_string(&mut x).unwrap();
        assert!(x.contains("w:ascii=\"Georgia\"") && x.contains("<w:sz w:val=\"25\"/>") && x.contains("w:line=\"362\""), "{x}");
    }
}
