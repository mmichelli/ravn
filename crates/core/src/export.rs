//! The transcript in the shapes other programs read.

use crate::{clock, Doc, Turn};
use std::io::Write;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format { Word, Text, Markdown, Srt, Vtt, Csv }

impl Format {
    pub const ALL: [Format; 6] = [Format::Word, Format::Text, Format::Markdown, Format::Srt, Format::Vtt, Format::Csv];
    pub fn extension(self) -> &'static str {
        match self { Format::Word => "docx", Format::Text => "txt", Format::Markdown => "md", Format::Srt => "srt", Format::Vtt => "vtt", Format::Csv => "csv" }
    }
    pub fn named(extension: &str) -> Option<Format> { Format::ALL.into_iter().find(|f| f.extension().eq_ignore_ascii_case(extension)) }
}

/// What goes into a text besides the words.
#[derive(Debug, Clone, Copy)]
pub struct With { pub speakers: bool, pub times: bool }
impl Default for With { fn default() -> Self { With { speakers: true, times: true } } }

fn name<'a>(doc: &'a Doc, turn: &Turn) -> &'a str { turn.speaker.and_then(|s| doc.speakers.get(s)).map_or("", |s| s.name.as_str()) }

pub fn export(doc: &Doc, format: Format, title: &str, with: With) -> Vec<u8> {
    let turns = || doc.turns.iter().filter(|t| !t.text.trim().is_empty());
    let head = |t: &Turn| -> String {
        let (who, at) = (if with.speakers { name(doc, t) } else { "" }, if with.times { format!("[{}]", clock(t.starts())) } else { String::new() });
        [who, at.as_str()].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" ")
    };
    match format {
        Format::Text => turns().map(|t| { let h = head(t); if h.is_empty() { format!("{}\n\n", t.text) } else { format!("{h}\n{}\n\n", t.text) } }).collect::<String>().into_bytes(),
        Format::Markdown => {
            let body: String = turns().map(|t| { let h = head(t); if h.is_empty() { format!("{}\n\n", t.text) } else { format!("**{h}**  \n{}\n\n", t.text) } }).collect();
            format!("# {title}\n\n{body}").into_bytes()
        }
        Format::Csv => {
            let q = |s: &str| format!("\"{}\"", s.replace('"', "\"\""));
            // With a mark at the start, Excel reads æ, ø and å as they are.
            let rows: String = turns().map(|t| format!("{},{},{},{}\r\n", stamp(t.starts(), '.'), stamp(t.ends(), '.'), q(name(doc, t)), q(&t.text))).collect();
            format!("\u{feff}start,end,speaker,text\r\n{rows}").into_bytes()
        }
        Format::Srt => cues(doc).iter().enumerate().map(|(i, c)| format!("{}\n{} --> {}\n{}\n\n", i + 1, stamp(c.start, ','), stamp(c.end, ','), c.lines.join("\n"))).collect::<String>().into_bytes(),
        Format::Vtt => {
            let safe = |s: &str| s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
            let body: String = cues(doc).iter().map(|c| {
                let who = if with.speakers && !c.who.is_empty() { format!("<v {}>", safe(&c.who)) } else { String::new() };
                format!("{} --> {}\n{who}{}\n\n", stamp(c.start, '.'), stamp(c.end, '.'), safe(&c.lines.join("\n")))
            }).collect();
            format!("WEBVTT\n\n{body}").into_bytes()
        }
        Format::Word => docx(title, &turns().map(|t| (head(t), t.text.clone())).collect::<Vec<_>>()),
    }
}

fn stamp(seconds: f64, point: char) -> String {
    let ms = (seconds.max(0.0) * 1000.0).round() as u64;
    format!("{:02}:{:02}:{:02}{point}{:03}", ms / 3_600_000, ms / 60_000 % 60, ms / 1000 % 60, ms % 1000)
}

/// One subtitle.
#[derive(Debug, Clone, PartialEq)]
pub struct Cue { pub start: f64, pub end: f64, pub lines: Vec<String>, pub who: String }

/// The usual limits for subtitles: letters in a line, lines at once, seconds on screen.
const LINE: usize = 42;
const LONGEST: f64 = 7.0;
const SHORTEST: f64 = 1.0;
/// A silence this long ends a subtitle.
const PAUSE: f64 = 1.0;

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
    let mut out: Vec<Cue> = Vec::new();
    for turn in &doc.turns {
        let who = name(doc, turn).to_string();
        let words: Vec<(&str, f64, f64)> = turn.words.iter().map(|w| (turn.word(w), w.start, w.end)).collect();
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
            out.push(Cue { start: part[0].1, end: part[n - 1].2, lines: lines(&text).unwrap_or_else(|| vec![text.join(" ")]), who: who.clone() });
            i += n;
        }
    }
    // Time enough to read, without running into the next one.
    for i in 0..out.len() {
        let next = out.get(i + 1).map_or(f64::MAX, |c| c.start);
        let c = &mut out[i];
        c.end = c.end.max(c.start + SHORTEST).min(next.max(c.start + 0.001));
    }
    out
}

fn docx(title: &str, turns: &[(String, String)]) -> Vec<u8> {
    // Word refuses a file with a control character in it.
    let safe = |s: &str| s.chars().filter(|c| !c.is_control()).collect::<String>().replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
    let p = |style: &str, text: &str| format!("<w:p><w:pPr><w:pStyle w:val=\"{style}\"/></w:pPr><w:r><w:t xml:space=\"preserve\">{}</w:t></w:r></w:p>", safe(text));
    let mut body = p("Title", title);
    for (head, text) in turns {
        if !head.is_empty() { body += &p("Speaker", head) }
        body += &p("Normal", text);
    }
    const W: &str = "xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\"";
    const X: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n";
    let style = |id: &str, name: &str, para: &str, run: &str| format!("<w:style w:type=\"paragraph\" w:styleId=\"{id}\"{}><w:name w:val=\"{name}\"/><w:pPr>{para}</w:pPr><w:rPr>{run}</w:rPr></w:style>", if id == "Normal" { " w:default=\"1\"" } else { "" });
    let files = [
        ("[Content_Types].xml", format!("{X}<Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\"><Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/><Default Extension=\"xml\" ContentType=\"application/xml\"/><Override PartName=\"/word/document.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml\"/><Override PartName=\"/word/styles.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.wordprocessingml.styles+xml\"/></Types>")),
        ("_rels/.rels", format!("{X}<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\"><Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument\" Target=\"word/document.xml\"/></Relationships>")),
        ("word/_rels/document.xml.rels", format!("{X}<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\"><Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles\" Target=\"styles.xml\"/></Relationships>")),
        ("word/styles.xml", format!("{X}<w:styles {W}>{}{}{}</w:styles>",
            style("Normal", "Normal", "<w:spacing w:after=\"160\" w:line=\"300\" w:lineRule=\"auto\"/>", "<w:sz w:val=\"22\"/>"),
            style("Title", "Title", "<w:spacing w:after=\"320\"/>", "<w:b/><w:sz w:val=\"36\"/>"),
            style("Speaker", "Speaker", "<w:keepNext/><w:spacing w:before=\"120\" w:after=\"0\"/>", "<w:b/><w:sz w:val=\"20\"/>"))),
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
        Doc::new(vec![Speaker { name: "Kari <3".into() }], vec![Turn::heard(Some(0), "", &words)])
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
    fn a_silence_ends_a_subtitle() {
        let mut d = doc("one two three four", 0.5);
        for w in &mut d.turns[0].words[2..] { w.start += 5.0; w.end += 5.0 }
        assert_eq!(cues(&d).iter().map(|c| c.lines[0].as_str()).collect::<Vec<_>>(), ["one two", "three four"]);
    }

    #[test]
    fn each_format_says_who_and_when() {
        let d = doc("Hei \"du\" & deg", 1.0);
        let out = |f| String::from_utf8(export(&d, f, "Intervju", With::default())).unwrap();
        assert_eq!(out(Format::Text), "Kari <3 [0:00]\nHei \"du\" & deg\n\n");
        assert_eq!(out(Format::Srt), "1\n00:00:00,000 --> 00:00:03,900\nHei \"du\" & deg\n\n");
        assert!(out(Format::Vtt).starts_with("WEBVTT\n\n00:00:00.000 --> 00:00:03.900\n<v Kari &lt;3>Hei \"du\" &amp; deg"));
        assert!(out(Format::Csv).ends_with("\"Kari <3\",\"Hei \"\"du\"\" & deg\"\r\n"));
        assert!(out(Format::Markdown).starts_with("# Intervju\n\n**Kari <3 [0:00]**  \n"));
        let plain = export(&d, Format::Text, "", With { speakers: false, times: false });
        assert_eq!(plain, "Hei \"du\" & deg\n\n".as_bytes());
    }

    #[test]
    fn the_word_file_holds_the_text() {
        use std::io::Read;
        let bytes = export(&doc("Blåbær & <fløte>", 1.0), Format::Word, "Intervju", With::default());
        let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
        let mut xml = String::new();
        zip.by_name("word/document.xml").unwrap().read_to_string(&mut xml).unwrap();
        assert!(xml.contains("Blåbær &amp; &lt;fløte&gt;") && xml.contains("Kari &lt;3 [0:00]"));
    }
}
