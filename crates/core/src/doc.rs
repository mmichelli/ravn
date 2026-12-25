//! The transcript, and what editing does to it.
//!
//! The text the user sees is the turns with a line break between them, so a
//! line in the editor is a turn: Enter splits one, and Backspace at the start
//! of one joins it to the turn before.  Positions are counted in characters
//! from the start of that text.
//!
//! One rule holds all of it together: a word nobody touched keeps its time.
//! Words that are typed or replaced share the time of what they replaced, so
//! the sound still follows the text after any amount of correcting.

use crate::look::{Look, Style};
use serde::{Deserialize, Serialize};

/// How sure a model was that does not say (NB-Whisper).  It is not the same as being sure.
pub const UNKNOWN: f32 = -1.0;

/// A player that was sent to where a word begins may stop a hair before it: that is still the word.
pub const NEARLY: f64 = 0.02;

/// A word: where it is in its turn's text, in characters, and when it was said, in seconds.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(from = "(usize, usize, f64, f64, f32)", into = "(usize, usize, f64, f64, f32)")]
pub struct Word {
    pub at: usize,
    pub len: usize,
    pub start: f64,
    pub end: f64,
    /// How sure the speech model was, from 0 to 1, or [`UNKNOWN`].  A word somebody typed is certain.
    pub sure: f32,
}

impl From<(usize, usize, f64, f64, f32)> for Word {
    fn from((at, len, start, end, sure): (usize, usize, f64, f64, f32)) -> Self { Word { at, len, start, end, sure } }
}
impl From<Word> for (usize, usize, f64, f64, f32) {
    fn from(w: Word) -> Self { (w.at, w.len, w.start, w.end, w.sure) }
}

/// What one person said before somebody else did, or before the user pressed Enter.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Turn {
    /// Which of [`Doc::speakers`] this is, if it is known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speaker: Option<usize>,
    pub text: String,
    #[serde(default)]
    pub words: Vec<Word>,
    /// When it starts and ends, for a turn with no words left in it.
    pub start: f64,
    pub end: f64,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub lang: String,
    /// Letters the user has styled.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub looks: Vec<Look>,
    /// Where its subtitles stand on the picture, as the numbers lie on a keypad: 7 is above to the left.  0 is the usual place, below in the middle.
    #[serde(default, skip_serializing_if = "usual")]
    pub spot: u8,
    /// The engine's voice it was heard in, until the user says who it is.
    #[serde(skip)]
    pub(crate) voice: Option<usize>,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Speaker {
    pub name: String,
    /// The user has said that this is the same person as another: what is still to be heard of them is the other's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub same_as: Option<usize>,
}
impl From<&str> for Speaker { fn from(name: &str) -> Speaker { Speaker { name: name.into(), same_as: None } } }

/// What the editor must do to show what the transcript has become: at `at`,
/// take `removed` characters away and put `inserted` there.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Change {
    pub at: usize,
    pub removed: usize,
    pub inserted: String,
    /// Where the cursor belongs afterwards.
    pub cursor: usize,
    /// The turns, first and last, whose letters may look otherwise now.
    #[serde(skip)]
    pub looks: Option<(usize, usize)>,
}

/// Something that can be undone: these turns took the place of those.
#[derive(Debug, Clone)]
struct Step {
    first: usize,
    before: Vec<Turn>,
    after: Vec<Turn>,
    speakers_before: Vec<Speaker>,
    speakers_after: Vec<Speaker>,
    cursor_before: usize,
    cursor_after: usize,
    /// Where typing would go on, while this step is a run of typing.
    typing: Option<usize>,
    timing: Option<Timing>,
    /// It is undone and redone with the step before it.
    joined: bool,
    /// Whole turns were taken out in it.
    took: bool,
}

/// A step that moved the times: whether it was a small push that the next one goes on with, and the pins before and after.
#[derive(Debug, Clone)]
struct Timing { push: bool, before: Vec<f64>, after: Vec<f64> }

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Doc {
    pub speakers: Vec<Speaker>,
    /// Which speaker each voice is that the engine tells apart.  The user may add people while it listens,
    /// so its numbers are not ours.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    voices: Vec<usize>,
    pub turns: Vec<Turn>,
    /// The moments the user has tied a word to: at most two, the times of today.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pins: Vec<f64>,
    /// Names for voices still to be heard, from those Ravn knows.
    #[serde(skip)]
    known: std::collections::BTreeMap<usize, String>,
    #[serde(skip)]
    undo: Vec<Step>,
    #[serde(skip)]
    redo: Vec<Step>,
    /// Where words were taken out by the last edit, and when they were said.  An editor replaces
    /// a word by deleting it and then typing: the new one gets the time of the old.
    #[serde(skip)]
    hole: Option<(usize, f64, f64)>,
    /// Whole turns that were taken out last: put back where they fit, they have their speakers and times again.
    #[serde(skip)]
    taken: Vec<Turn>,
    /// A turn all of whose text was taken out just now.  When its line goes next, as with Emacs' `C-k C-k`, the turn was taken out whole.
    #[serde(skip)]
    emptied: Option<(usize, Turn)>,
}

pub(crate) fn chars(s: &str) -> usize { s.chars().count() }
fn byte(s: &str, at: usize) -> usize { s.char_indices().nth(at).map_or(s.len(), |(b, _)| b) }
fn cut(s: &str, from: usize, to: usize) -> &str { &s[byte(s, from)..byte(s, to)] }

/// Whether two texts differ in nothing but small and capital letters.
fn same_letters(a: &str, b: &str) -> bool { a.chars().flat_map(char::to_uppercase).eq(b.chars().flat_map(char::to_uppercase)) }

/// The words of a text: where each starts, and how long it is.
fn split(text: &str) -> Vec<(usize, usize)> {
    let (mut words, mut from) = (Vec::new(), None);
    let mut n = 0;
    for (i, c) in text.chars().enumerate() {
        n = i + 1;
        match (c.is_whitespace(), from) {
            (false, None) => from = Some(i),
            (true, Some(f)) => { words.push((f, i - f)); from = None }
            _ => {}
        }
    }
    if let Some(f) = from { words.push((f, n - f)) }
    words
}

impl Turn {
    /// The letters of the word a place is in or beside, without the signs around it.
    pub fn word_around(&self, at: usize) -> (usize, usize) {
        let all: Vec<char> = self.text.chars().collect();
        let of = |c: &char| c.is_alphanumeric() || matches!(c, '\'' | '’' | '-');
        let a = all[..at].iter().rposition(|c| !of(c)).map_or(0, |i| i + 1);
        (a, all[at..].iter().position(|c| !of(c)).map_or(all.len(), |i| at + i))
    }
    pub fn len(&self) -> usize { chars(&self.text) }
    pub fn is_empty(&self) -> bool { self.text.is_empty() }
    pub fn starts(&self) -> f64 { self.words.first().map_or(self.start, |w| w.start) }
    pub fn ends(&self) -> f64 { self.words.last().map_or(self.end, |w| w.end) }
    pub fn word(&self, w: &Word) -> &str { cut(&self.text, w.at, w.at + w.len) }

    /// A turn from words as they were heard.
    pub fn heard(speaker: Option<usize>, lang: &str, words: &[(String, f64, f64, f32)]) -> Turn {
        let mut turn = Turn { speaker, lang: lang.into(), start: words.first().map_or(0.0, |w| w.1), end: words.last().map_or(0.0, |w| w.2), ..Turn::default() };
        let mut at = 0;
        for (text, start, end, sure) in words {
            let text = text.trim();
            if text.is_empty() { continue }
            if at > 0 { turn.text.push(' '); at += 1 }
            let len = chars(text);
            turn.text.push_str(text);
            turn.words.push(Word { at, len, start: *start, end: *end, sure: *sure });
            at += len;
        }
        turn
    }

    /// Replace characters `from..to` with `new`, which has no line break in it.
    /// Words that are neither changed nor joined to what is new keep their times.
    /// `hole` is when the words were said that stood here until a moment ago.
    fn replace(&mut self, from: usize, to: usize, new: &str, hole: Option<(f64, f64)>) {
        let added = chars(new);
        let (starts, ends) = (self.starts(), self.ends());
        let text = format!("{}{}{}", cut(&self.text, 0, from), new, cut(&self.text, to, self.len()));
        // In the new text, what is untouched ends at `from` and starts again at `from + added`.
        let found = split(&text);
        let word_at = |at: usize, len: usize| self.words.binary_search_by_key(&at, |w| w.at).ok().filter(|&i| self.words[i].len == len);
        let kept = |&(at, len): &(usize, usize)| if at + len <= from { word_at(at, len) } else if at >= from + added { word_at(at - added - from + to, len) } else { None };
        let old: Vec<Option<usize>> = found.iter().map(kept).collect();
        let mut words: Vec<Word> = Vec::with_capacity(found.len());
        while words.len() < found.len() {
            let i = words.len();
            if let Some(k) = old[i] { words.push(Word { at: found[i].0, ..self.words[k].clone() }); continue }
            // A run of new words has the time of those it took the place of, or else what is between the words on either side.
            let run = i..(i..old.len()).find(|&j| old[j].is_some()).unwrap_or(old.len());
            let before = i.checked_sub(1).and_then(|j| old[j]);
            let after = old.get(run.end).copied().flatten();
            let gone = &self.words[before.map_or(0, |k| k + 1)..after.unwrap_or(self.words.len())];
            if gone.len() == run.len() {
                for (&(at, len), w) in found[run].iter().zip(gone) {
                    let sure = if same_letters(cut(&text, at, at + len), self.word(w)) { w.sure } else { 1.0 };
                    words.push(Word { at, len, sure, ..w.clone() });
                }
                continue
            }
            let low = before.map_or(starts, |k| self.words[k].end);
            let high = after.map_or(ends, |k| self.words[k].start).max(low);
            let start = gone.first().map(|w| w.start).or(hole.map(|h| h.0)).unwrap_or(low).clamp(low, high);
            let end = gone.last().map(|w| w.end).or(hole.map(|h| h.1)).unwrap_or(high).clamp(start, high);
            let letters: usize = found[run.clone()].iter().map(|f| f.1).sum();
            let mut t = start;
            for &(at, len) in &found[run] {
                let share = (end - start) * len as f64 / letters.max(1) as f64;
                words.push(Word { at, len, start: t, end: t + share, sure: 1.0 });
                t += share;
            }
        }
        (self.start, self.end) = (starts, ends);
        let gone = cut(&self.text, from, to);
        if !same_letters(gone, new) { crate::look::edited(&mut self.looks, from, to - from, new) } else if added != to - from {
            // "ß" is two capitals.
            let place = |at: usize| if at <= from { at } else if at >= to { at - to + from + added } else {
                let upper = gone.chars().take(at - from).flat_map(char::to_uppercase).count();
                let mut n = 0;
                from + new.chars().take_while(|c| { let on = n < upper; n += c.to_uppercase().count(); on }).count()
            };
            for l in &mut self.looks { let end = place(l.at + l.len); l.at = place(l.at); l.len = end - l.at }
        }
        self.text = text;
        self.words = words;
    }

    /// Everything from character `at` on, as a turn of its own.
    fn split_off(&mut self, at: usize) -> Turn {
        let (starts, ends) = (self.starts(), self.ends());
        // A word cut in two is two words, each with its part of the time.
        if let Some(i) = self.words.iter().position(|w| w.at < at && at < w.at + w.len) {
            let w = self.words[i].clone();
            let left = at - w.at;
            let mid = w.start + (w.end - w.start) * left as f64 / w.len as f64;
            self.words[i] = Word { len: left, end: mid, ..w.clone() };
            self.words.insert(i + 1, Word { at, len: w.len - left, start: mid, ..w });
        }
        let n = self.words.iter().position(|w| w.at >= at).unwrap_or(self.words.len());
        let words: Vec<Word> = self.words.split_off(n).into_iter().map(|w| Word { at: w.at - at, ..w }).collect();
        let looks = self.looks.iter().filter(|l| l.at + l.len > at).map(|l| { let from = l.at.max(at); Look { at: from - at, len: l.at + l.len - from, ..*l } }).collect();
        let rest = self.text.split_off(byte(&self.text, at));
        crate::look::tidy(&mut self.looks, at);
        let mid = words.first().map(|w| w.start).or(self.words.last().map(|w| w.end)).unwrap_or(ends);
        let new = Turn { speaker: self.speaker, text: rest, words, start: mid, end: ends, lang: self.lang.clone(), looks, spot: self.spot, voice: self.voice };
        (self.start, self.end) = (starts, mid);
        new
    }

    /// No spaces at its end.
    fn trim_end(&mut self) {
        self.text.truncate(self.text.trim_end().len());
        let len = self.len();
        crate::look::tidy(&mut self.looks, len);
    }
    /// No spaces where it begins.
    fn trim_start(&mut self) {
        let gap = chars(&self.text) - chars(self.text.trim_start());
        if gap > 0 { self.replace(0, gap, "", None) }
    }

    /// Put `next` after this turn, in this speaker's voice.  `len` is how long this one is, and is kept so.  Returns where the join is.
    /// When one of them is empty, the other is as it was.
    fn join(&mut self, len: &mut usize, next: &Turn) -> usize {
        let join = *len;
        if next.is_empty() { return join }
        if self.is_empty() { (*self, *len) = (next.clone(), next.len()); return 0 }
        let (starts, ends) = (self.starts(), next.ends());
        if !self.text.ends_with(' ') && !next.text.starts_with(' ') { self.text.push(' '); *len += 1 }
        let at = *len;
        self.text.push_str(&next.text);
        *len += next.len();
        self.words.extend(next.words.iter().map(|w| Word { at: w.at + at, ..w.clone() }));
        self.looks.extend(next.looks.iter().map(|l| Look { at: l.at + at, ..*l }));
        if self.speaker.is_none() { (self.speaker, self.voice) = (next.speaker, next.voice) }
        (self.start, self.end) = (starts, ends);
        join
    }

    /// Turns made one, and where the last of them begins in it.
    fn one(turns: &[Turn]) -> (Turn, usize) {
        let (mut all, mut join) = (turns[0].clone(), 0);
        let mut len = all.len();
        for next in &turns[1..] { join = all.join(&mut len, next) }
        crate::look::tidy(&mut all.looks, len);
        (all, join)
    }

    /// Be said by whoever said that one, and be shown where it is.
    fn said_as(&mut self, other: &Turn) { (self.speaker, self.voice, self.lang, self.spot) = (other.speaker, other.voice, other.lang.clone(), other.spot) }
}

/// Several lines put in between what was before them and what was after, of which nothing is touched.  The turns, and where the cursor is in them.
fn put_between(mut left: Turn, mut right: Turn, head: &str, middle: &[&str], last: &str) -> (Vec<Turn>, (usize, usize)) {
    let when = right.starts();
    let empty = Turn { text: String::new(), words: vec![], looks: vec![], start: when, end: when, ..left.clone() };
    if right.is_empty() { right.said_as(&left) }
    left.end = when;
    left.replace(left.len(), left.len(), head, None);
    let mut turns = vec![left];
    for line in middle {
        let mut turn = empty.clone();
        turn.replace(0, 0, line, None);
        turns.push(turn);
    }
    for turn in &mut turns { turn.trim_end() }
    let blank = last.trim().is_empty();
    if blank { right.trim_start() } else { right.replace(0, 0, last, None) }
    turns.push(right);
    let at = if blank { 0 } else { chars(last) };
    (turns, (middle.len() + 1, at))
}

impl Doc {
    pub fn new(speakers: Vec<Speaker>, turns: Vec<Turn>) -> Doc { Doc { speakers, turns, ..Doc::default() } }

    /// The whole text, a turn a line.
    pub fn text(&self) -> String {
        let mut out = String::with_capacity(self.turns.iter().map(|t| t.text.len() + 1).sum());
        for (i, t) in self.turns.iter().enumerate() {
            if i > 0 { out.push('\n') }
            out.push_str(&t.text);
        }
        out
    }

    /// Where a turn starts in the text.
    pub fn offset(&self, turn: usize) -> usize { self.turns[..turn.min(self.turns.len())].iter().map(|t| t.len() + 1).sum() }

    /// The turn a character is in, and how far into it.
    pub fn place(&self, at: usize) -> (usize, usize) {
        let mut left = at;
        for (i, t) in self.turns.iter().enumerate() {
            let n = t.len();
            if left <= n { return (i, left) }
            left -= n + 1;
        }
        let last = self.turns.len().saturating_sub(1);
        (last, self.turns.last().map_or(0, Turn::len))
    }

    /// The word that is being said at `time`, as a turn and a word in it: the last one that has begun.
    pub fn word_at_time(&self, time: f64) -> Option<(usize, usize)> {
        let after = self.turns.partition_point(|t| t.starts() <= time);
        // An empty turn has nothing to show; the one before it has.
        (0..after).rev().find_map(|i| {
            let n = self.turns[i].words.partition_point(|w| w.start <= time);
            n.checked_sub(1).map(|w| (i, w))
        })
    }

    /// Whose turn it is at a time; `None` when it is nobody's.
    pub fn turn_at_time(&self, time: f64) -> Option<usize> {
        let i = self.turns.partition_point(|t| t.ends() < time);
        self.turns.get(i).filter(|t| t.starts() <= time).map(|_| i)
    }

    /// The word a written time points at.  Times are written without their fractions, so it is
    /// the first that begins within that second; or else the one being said.
    pub fn word_from(&self, time: f64) -> Option<(usize, usize)> {
        let near = self.turns.iter().enumerate().skip(self.turns.partition_point(|t| t.ends() < time)).take(3)
            .find_map(|(i, t)| t.words.iter().position(|w| (time..time + 1.0).contains(&w.start)).map(|w| (i, w)));
        near.or_else(|| self.word_at_time(time))
    }

    /// When the word at a character was said: the word it is in, or the next one.
    pub fn time_at(&self, at: usize) -> f64 {
        let (i, c) = self.place(at);
        let Some(t) = self.turns.get(i) else { return 0.0 };
        t.words.iter().find(|w| c < w.at + w.len).map_or_else(|| t.ends(), |w| w.start)
    }

    /// When the sentence at a character begins, within its turn.
    pub fn sentence_at(&self, at: usize) -> f64 {
        let (i, c) = self.place(at);
        let Some(t) = self.turns.get(i) else { return 0.0 };
        let Some(last) = t.words.len().checked_sub(1) else { return t.starts() };
        let mut w = t.words.iter().position(|w| c < w.at + w.len).unwrap_or(last);
        // "kl. ti" is no new sentence.
        let begins = |w: usize| t.word(&t.words[w - 1]).trim_end_matches(['"', '”', '»', ')', '\'']).ends_with(['.', '?', '!', '…']) && !t.word(&t.words[w]).starts_with(char::is_lowercase);
        while w > 0 && !begins(w) { w -= 1 }
        t.words[w].start
    }

    /// Give these turns other times, and the pins with them.  No letter changes.  `push`: goes on with a push just before it.
    pub(crate) fn retime(&mut self, turns: std::ops::RangeInclusive<usize>, push: bool, pins: Vec<f64>, cursor: usize, time: impl Fn(f64) -> f64) {
        let (first, last) = (*turns.start(), *turns.end());
        let before = self.turns[first..=last].to_vec();
        for t in &mut self.turns[first..=last] {
            (t.start, t.end) = (time(t.start), time(t.end));
            for w in &mut t.words { (w.start, w.end) = (time(w.start), time(w.end)) }
        }
        let after = self.turns[first..=last].to_vec();
        self.hole = None;
        let was = std::mem::replace(&mut self.pins, pins.clone());
        let same = push && self.redo.is_empty();
        if let Some(s) = self.undo.last_mut().filter(|s| same && s.first == first && s.after.len() == after.len()) {
            if let Some(t) = s.timing.as_mut().filter(|t| t.push) { (s.after, t.after) = (after, pins); return }
        }
        let speakers = self.speakers.clone();
        self.push(Step { first, before, after, speakers_before: speakers.clone(), speakers_after: speakers, cursor_before: cursor, cursor_after: cursor, typing: None, timing: Some(Timing { push, before: was, after: pins }), joined: false, took: false });
    }

    /// Where a word is in the text: its first character, and its length.
    pub fn span(&self, turn: usize, word: usize) -> Option<(usize, usize)> {
        let w = self.turns.get(turn)?.words.get(word)?;
        Some((self.offset(turn) + w.at, w.len))
    }

    /// The user typed, pasted or deleted: at `at`, `removed` characters went and `new` came.
    /// The editor may show something slightly different from what was typed (no doubled
    /// space where turns meet); the change returned says what, from the text before.
    pub fn edit(&mut self, at: usize, removed: usize, new: &str) -> Change {
        if self.turns.is_empty() { self.turns.push(Turn::default()) }
        let new = new.replace("\r\n", "\n").replace(['\r', '\u{2028}', '\u{2029}'], "\n");
        let ((first, from), (last, to)) = (self.place(at), self.place(at + removed));
        let before: Vec<Turn> = self.turns[first..=last].to_vec();
        let hole = self.hole.take().filter(|h| h.0 == at && removed == 0).map(|h| (h.1, h.2));
        if first == last && removed > 0 && new.is_empty() {
            let gone: Vec<&Word> = before[0].words.iter().filter(|w| w.at < to && w.at + w.len > from).collect();
            if let (Some(a), Some(b)) = (gone.first(), gone.last()) { self.hole = Some((at, a.start, b.end)) }
        }
        let lines: Vec<&str> = new.split('\n').collect();
        let (n, foot) = (last - first, &before[last - first]);
        let (from_end, to_end) = (from == before[0].len(), to == foot.len());
        let only_breaks = n > 0 && lines.len() == 1 && from_end && to == 0 && before[1..n].iter().flat_map(|t| t.text.split_whitespace()).eq(new.split_whitespace());
        let emptied = self.emptied.take();
        let mut took = false;
        if n == 0 && new.is_empty() && from == 0 && to_end && removed > 0 { self.emptied = Some((first, foot.clone())) }
        let (mut turns, cursor) = if only_breaks {
            let gone = if before[0].is_empty() { first } else { last };
            if let Some((_, turn)) = emptied.filter(|e| n == 1 && e.0 == gone && before[gone - first].is_empty()) { (self.taken, took) = (vec![turn], true) }
            let (turn, join) = Turn::one(&before);
            (vec![turn], (0, join))
        } else if n > 0 && new.is_empty() && ((from, to) == (0, 0) || (from_end && to_end)) {
            // Whole turns were taken out: the one that is left is as it was, with its own speaker and times.
            let (left, gone) = if from == 0 && to == 0 { (foot, &before[..n]) } else { (&before[0], &before[1..]) };
            if gone.iter().any(|t| !t.is_empty()) { (self.taken, took) = (gone.to_vec(), true) }
            (vec![left.clone()], (0, from))
        } else if n > 0 && lines.len() == n + 1 {
            let mut turns = before.clone();
            for (i, (t, line)) in turns.iter_mut().zip(&lines).enumerate() {
                let end = if i == n { to } else { t.len() };
                t.replace(if i == 0 { from } else { 0 }, end, line, None);
            }
            (turns, (n, chars(lines[n])))
        } else if let [head, middle @ .., last_line] = &lines[..] {
            let mut left = before[0].clone();
            let right = if n == 0 { left.split_off(from).split_off(to - from) } else { left.split_off(from); foot.clone().split_off(to) };
            put_between(left, right, head, middle, last_line)
        } else {
            // Taking out and putting in is one replacement, so that what is new gets the time of what went.
            let mut turn = if n == 0 { before[0].clone() } else { Turn::one(&[before[0].clone(), foot.clone()]).0 };
            let end = turn.len() - (foot.len() - to);
            turn.replace(from, end, lines[0], hole);
            // One word that is written is a word somebody has looked at.
            if n == 0 && new.split_whitespace().count() == 1 {
                let end = from + chars(&new);
                for w in turn.words.iter_mut().filter(|w| w.at < end && w.at + w.len > from) { w.sure = 1.0 }
            }
            // What is left of the last one is still said by who said it.
            if n > 0 && !to_end && from == 0 { turn.said_as(foot) }
            (vec![turn], (0, from + chars(lines[0])))
        };
        if removed == 0 { self.put_back(first, from, &before[0], &mut turns) }

        let start = self.offset(first);
        let old: String = before.iter().map(|t| t.text.as_str()).collect::<Vec<_>>().join("\n");
        let now: String = turns.iter().map(|t| t.text.as_str()).collect::<Vec<_>>().join("\n");
        let cursor = start + turns[..cursor.0].iter().map(|t| t.len() + 1).sum::<usize>() + cursor.1.min(turns[cursor.0].len());
        // A run of typing is one step, up to the end of a word.
        let letter = removed == 0 && chars(&new) == 1 && new != "\n";
        let goes_on = letter && self.redo.is_empty() && self.undo.last().is_some_and(|s| s.typing == Some(at) && s.first == first && s.after.len() == 1);
        self.turns.splice(first..=last, turns.iter().cloned());
        let n = turns.len();
        let typing = (letter && !new.starts_with(char::is_whitespace)).then_some(cursor);
        if goes_on {
            let step = self.undo.last_mut().expect("just looked at");
            step.after = turns;
            step.cursor_after = cursor;
            step.typing = typing;
        } else {
            self.push(Step { first, before, after: turns, speakers_before: self.speakers.clone(), speakers_after: self.speakers.clone(), cursor_before: at + removed, cursor_after: cursor, typing, timing: None, joined: false, took });
        }
        Change { cursor, looks: Some((first, first + n - 1)), ..difference(start, &old, &now) }
    }

    /// Turns came in above or below `beside`.  Are they those that were taken out, and is this where they were said?
    fn put_back(&self, at: usize, from: usize, beside: &Turn, turns: &mut [Turn]) {
        let n = self.taken.len();
        if n == 0 || turns.len() != n + 1 { return }
        let above = from == 0 && turns[n].text == beside.text;
        if !above && turns[0].text != beside.text { return }
        let new = if above { 0..n } else { 1..n + 1 };
        if turns[new.clone()].iter().zip(&self.taken).any(|(a, b)| a.text.trim() != b.text.trim()) { return }
        let earlier = if above { at.checked_sub(1).map(|i| &self.turns[i]) } else { Some(beside) };
        let later = if above { Some(beside) } else { self.turns.get(at + 1) };
        let fits = earlier.is_none_or(|t| t.ends() <= self.taken[0].starts() + NEARLY) && later.is_none_or(|t| self.taken[n - 1].ends() <= t.starts() + NEARLY);
        for (new, was) in turns[new].iter_mut().zip(&self.taken) {
            if fits { *new = was.clone() } else {
                new.said_as(was);
                if new.text == was.text {
                    new.looks.clone_from(&was.looks);
                    for (w, old) in new.words.iter_mut().zip(&was.words) { w.sure = old.sure }
                }
            }
            // Two may have been made one person since.
            new.speaker = new.speaker.and_then(|s| self.speakers.get(s).map(|who| who.same_as.unwrap_or(s)));
        }
        if fits { turns[if above { n } else { 0 }] = beside.clone() }
    }

    /// Nothing before this can be undone any more: the words have other times.
    pub(crate) fn forget(&mut self) { self.undo.clear(); self.redo.clear(); self.pins.clear() }
    fn push(&mut self, step: Step) { self.undo.push(step); self.redo.clear() }

    /// Change turns `first..first + n` in one step that can be undone.
    fn step(&mut self, first: usize, n: usize, cursor: usize, change: impl FnOnce(&mut Vec<Speaker>, &mut Vec<Turn>)) -> Change {
        let before = self.turns[first..first + n].to_vec();
        let speakers_before = self.speakers.clone();
        let mut after = before.clone();
        change(&mut self.speakers, &mut after);
        if after == before && self.speakers == speakers_before { return Change { at: cursor, cursor, ..Change::default() } }
        self.turns.splice(first..first + n, after.iter().cloned());
        let start = self.offset(first);
        let done = Change { cursor, looks: relooked(first, &before, &after), ..difference(start, &joined(&before), &joined(&after)) };
        self.push(Step { first, before, after, speakers_before, speakers_after: self.speakers.clone(), cursor_before: cursor, cursor_after: cursor, typing: None, timing: None, joined: false, took: false });
        done
    }

    /// Say who has these turns.
    pub fn set_speaker(&mut self, turns: std::ops::RangeInclusive<usize>, speaker: Option<usize>, cursor: usize) -> Change {
        let (first, last) = (*turns.start(), (*turns.end()).min(self.turns.len().saturating_sub(1)));
        if first > last || self.turns.is_empty() { return Change::default() }
        self.step(first, last - first + 1, cursor, |_, all| for t in all { if t.speaker != speaker { (t.speaker, t.voice) = (speaker, None) } })
    }

    /// Have the subtitles of these turns stand here on the picture ([`Turn::spot`]).
    pub fn put(&mut self, turns: std::ops::RangeInclusive<usize>, spot: u8, cursor: usize) -> Change {
        let (first, last) = (*turns.start(), (*turns.end()).min(self.turns.len().saturating_sub(1)));
        if first > last || self.turns.is_empty() || spot > 9 { return Change { at: cursor, cursor, ..Change::default() } }
        let spot = if spot == 2 { 0 } else { spot };
        self.step(first, last - first + 1, cursor, |_, all| for t in all { t.spot = spot })
    }

    /// Style the letters from one place to another, or the word there when they are the same.  When all of it looks so already,
    /// that is taken away.  No style: all are taken away.
    pub fn style(&mut self, from: usize, to: usize, style: Option<Style>, cursor: usize) -> Change {
        if self.turns.is_empty() { return Change { at: cursor, cursor, ..Change::default() } }
        let ((first, a), (last, z)) = (self.place(from.min(to)), self.place(from.max(to)));
        let (a, z) = if from == to { self.turns[first].word_around(a) } else { (a, z) };
        if first == last && a == z { return Change { at: cursor, cursor, ..Change::default() } }
        let part = |i: usize, t: &Turn| (if i > 0 { 0 } else { a }, if first + i < last { t.len() } else { z });
        let off = style.is_some_and(|s| self.turns[first..=last].iter().enumerate().all(|(i, t)| { let (a, z) = part(i, t); a >= z || crate::look::has(&t.looks, a, z, s) }));
        self.step(first, last - first + 1, cursor, |_, turns| for (i, t) in turns.iter_mut().enumerate() {
            let (a, z) = part(i, t);
            if a >= z { continue }
            match style {
                Some(s) if off => crate::look::take(&mut t.looks, a, z, s),
                Some(s) => crate::look::give(&mut t.looks, a, z, s),
                None => for s in Style::ALL { crate::look::take(&mut t.looks, a, z, s) },
            }
            let len = t.len();
            crate::look::tidy(&mut t.looks, len);
        })
    }

    /// The people there are to choose from, by their numbers: not those who turned out to be somebody else.
    pub fn people(&self) -> Vec<usize> { (0..self.speakers.len()).filter(|&i| self.speakers[i].same_as.is_none()).collect() }

    /// The speaker a voice of the engine's belongs to; somebody new the first time it is heard.
    pub(crate) fn voice(&mut self, voice: usize, name: impl Fn(usize) -> String) -> usize {
        while self.voices.len() <= voice {
            if let Some(name) = self.known.get(&self.voices.len()).cloned() { let who = self.speaker_named(&name); self.voices.push(who); continue }
            self.voices.push(self.speakers.len());
            // "Speaker 2" may be a name somebody has given already.
            let name = (self.voices.len()..).map(&name).find(|n| self.speakers.iter().all(|s| s.name != *n)).expect("there are more numbers than people");
            self.speakers.push(Speaker::from(name.as_str()));
        }
        let who = self.voices[voice];
        self.speakers[who].same_as.unwrap_or(who)
    }

    /// What is kept in the file, without what can be undone.
    pub(crate) fn plain(&self) -> Doc { Doc { speakers: self.speakers.clone(), voices: self.voices.clone(), turns: self.turns.clone(), pins: self.pins.clone(), ..Doc::default() } }

    /// Just read from a file: false when it speaks of people who are not in it.
    pub(crate) fn mend(&mut self, finished: bool) -> bool {
        // From before voices were kept: they were numbered as the people were.
        if self.voices.is_empty() && !self.turns.is_empty() && !finished { self.voices = (0..self.speakers.len()).collect() }
        let n = self.speakers.len();
        self.voices.iter().all(|&v| v < n) && self.turns.iter().all(|t| t.speaker.is_none_or(|s| s < n)) && self.speakers.iter().all(|s| s.same_as.is_none_or(|i| i < n))
    }

    /// When each voice has been heard so far, as the user has put it right: what the engine needs to know them again
    /// when it goes on.  "0:12.000-15.500,20.100-24.000;1:…"
    pub fn so_far(&self) -> String {
        self.voices.iter().enumerate().filter_map(|(v, &who)| {
            let places = crate::voices::places(&self.said_by(self.speakers[who].same_as.unwrap_or(who)));
            (!places.is_empty()).then(|| format!("{v}:{places}"))
        }).collect::<Vec<_>>().join(";")
    }

    /// Whose these voices are, before anything they say is heard.  Those heard already keep the names they have.
    pub fn known(&mut self, names: std::collections::BTreeMap<usize, String>) -> Vec<String> {
        self.known.extend(names);
        self.known.range(self.voices.len()..).map(|(_, n)| n.clone()).collect()
    }

    /// When somebody speaks: the turns to learn a voice from.
    pub fn said_by(&self, speaker: usize) -> Vec<(f64, f64)> {
        self.turns.iter().filter(|t| t.speaker == Some(speaker)).filter_map(|t| Some((t.words.first()?.start, t.words.last()?.end))).collect()
    }

    /// The speaker of this name, added when there is none.
    pub fn speaker_named(&mut self, name: &str) -> usize {
        let name = name.trim();
        self.speakers.iter().position(|s| s.same_as.is_none() && s.name.to_lowercase() == name.to_lowercase()).unwrap_or_else(|| {
            self.speakers.push(Speaker::from(name));
            self.speakers.len() - 1
        })
    }

    /// Give a speaker another name, everywhere.  A name somebody else has makes the two one person.
    pub fn rename_speaker(&mut self, speaker: usize, name: &str, cursor: usize) -> Change {
        let name = name.trim().to_string();
        if name.is_empty() || speaker >= self.speakers.len() { return Change { at: cursor, cursor, ..Change::default() } }
        let same = self.speakers.iter().position(|s| s.same_as.is_none() && s.name.to_lowercase() == name.to_lowercase()).filter(|&i| i != speaker);
        // Another name changes no turn.
        let n = if same.is_some() { self.turns.len() } else { 0 };
        self.step(0, n, cursor, |speakers, turns| match same {
            Some(other) => {
                for t in turns { if t.speaker == Some(speaker) { t.speaker = Some(other) } }
                for s in speakers.iter_mut() { if s.same_as == Some(speaker) { s.same_as = Some(other) } }
                speakers[speaker].same_as = Some(other);
            }
            None => speakers[speaker].name = name,
        })
    }

    /// Replace every one of these places (first character, length) with `new`, as one step.
    pub fn replace_all(&mut self, places: &[(usize, usize)], new: &str, cursor: usize) -> Change {
        if self.turns.is_empty() || new.contains('\n') { return Change { at: cursor, cursor, ..Change::default() } }
        let mut spots: Vec<(usize, usize, usize)> = places.iter().map(|&(at, len)| { let (t, c) = self.place(at); (t, c, len) }).collect();
        spots.sort_unstable();
        let n = self.turns.len();
        self.step(0, n, cursor, |_, turns| for &(t, c, len) in spots.iter().rev() {
            let end = (c + len).min(turns[t].len());
            turns[t].replace(c, end, new, None);
        })
    }

    pub fn can_undo(&self) -> bool { !self.undo.is_empty() }
    pub fn can_redo(&self) -> bool { !self.redo.is_empty() }

    /// How many steps can be undone: to make one of all that come after ([`Doc::one_step_since`]).
    pub fn steps(&self) -> usize { self.undo.len() }
    /// Something is copied, so what is put in next is not what was taken out before.
    pub fn copied(&mut self) { self.taken.clear() }
    /// What was typed.  A slow computer sends several letters at once: they are undone as if they had come one by one.
    pub fn typed(&mut self, at: usize, removed: usize, new: &str) -> Change {
        let n = chars(new);
        // As much as this at once is not typing.
        if removed > 0 || !(2..=40).contains(&n) || new.contains('\n') { return self.edit(at, removed, new) }
        let mut change = self.edit(at, 0, &cut(new, 0, 1));
        for i in 1..n { change = self.edit(at + i, 0, &cut(new, i, i + 1)) }
        Change { at, removed: 0, inserted: new.to_string(), ..change }
    }

    /// Something begins that is not a letter more: typing after it is another step.  How many steps there are.
    pub fn begin(&mut self) -> usize { if let Some(s) = self.undo.last_mut() { s.typing = None } self.undo.len() }
    /// The steps after each of these numbers, up to the next one, are undone and redone as one.
    pub fn one_step_since(&mut self, runs: &[usize]) {
        for (i, &from) in runs.iter().enumerate() {
            let to = runs.get(i + 1).copied().unwrap_or(usize::MAX).min(self.undo.len());
            for s in self.undo.iter_mut().take(to).skip(from + 1) { s.joined = true }
        }
    }

    /// Any part of the text.
    pub fn slice(&self, from: usize, to: usize) -> String {
        let ((first, a), (last, z)) = (self.place(from), self.place(to));
        let part = |i: usize| { let t = &self.turns[i]; cut(&t.text, if i == first { a } else { 0 }, if i == last { z } else { t.len() }) };
        if self.turns.is_empty() || from >= to { String::new() } else { (first..=last).map(part).collect::<Vec<_>>().join("\n") }
    }

    pub fn undo(&mut self) -> Option<Change> { self.go(Doc::undo_one) }
    pub fn redo(&mut self) -> Option<Change> { self.go(Doc::redo_one) }

    /// One step, and those that belong to it, told as one change.
    fn go(&mut self, one: fn(&mut Doc) -> Option<Change>) -> Option<Change> {
        let (turns, mut all) = (self.turns.len(), one(self)?);
        // The part of the text that changed: where it begins, and where it ended and ends.
        let (mut start, mut was, mut is) = (all.at, all.at + all.removed, all.at + chars(&all.inserted));
        let mut several = false;
        // What was undone last is on top of what can be redone; and what will be redone next is too.
        while self.redo.last().is_some_and(|s| s.joined) {
            let Some(c) = one(self) else { break };
            several = true;
            let end = is.max(c.at + c.removed);
            (start, was, is) = (start.min(c.at), was + end - is, end - c.removed + chars(&c.inserted));
            all.cursor = c.cursor;
            all.looks = match (all.looks, c.looks) { (Some(a), Some(b)) => Some((a.0.min(b.0), a.1.max(b.1))), (a, b) => a.or(b) };
        }
        if !several { return Some(all) }
        let moved = turns.abs_diff(self.turns.len());
        let looks = all.looks.map(|(a, z)| (a.saturating_sub(moved), (z + moved).min(self.turns.len().saturating_sub(1))));
        Some(Change { at: start, removed: was - start, inserted: self.slice(start, is), cursor: all.cursor, looks })
    }

    fn undo_one(&mut self) -> Option<Change> {
        let mut step = self.undo.pop()?;
        step.typing = None;
        // They are back, so what is put in next is not them.
        if step.took { self.taken.clear() }
        if let Some(t) = &step.timing { self.pins = t.before.clone() }
        self.names(&step.speakers_before);
        let change = self.swap(step.first, step.after.len(), &step.before, step.cursor_before);
        self.redo.push(step);
        Some(change)
    }

    fn redo_one(&mut self) -> Option<Change> {
        let step = self.redo.pop()?;
        if let Some(t) = &step.timing { self.pins = t.after.clone() }
        self.names(&step.speakers_after);
        let change = self.swap(step.first, step.before.len(), &step.after, step.cursor_after);
        self.undo.push(step);
        Some(change)
    }

    /// The names as they were.  Whoever has been heard since is still there.
    fn names(&mut self, were: &[Speaker]) {
        let since = self.speakers.split_off(were.len().min(self.speakers.len()));
        self.speakers = were.iter().cloned().chain(since).collect();
    }

    fn swap(&mut self, first: usize, n: usize, with: &[Turn], cursor: usize) -> Change {
        let (old, looks) = (joined(&self.turns[first..first + n]), relooked(first, &self.turns[first..first + n], with));
        self.turns.splice(first..first + n, with.iter().cloned());
        // Turns heard since belong to whoever their voice is now that two people are one, or two again.
        let (speakers, voices) = (&self.speakers, &self.voices);
        let since = first + with.len();
        for (i, t) in self.turns.iter_mut().enumerate() {
            if (first..since).contains(&i) { continue }
            if let Some(&who) = t.voice.and_then(|v| voices.get(v)) { t.speaker = Some(speakers[who].same_as.unwrap_or(who)) }
        }
        Change { cursor, looks, ..difference(self.offset(first), &old, &joined(with)) }
    }
}

fn joined(turns: &[Turn]) -> String { turns.iter().map(|t| t.text.as_str()).collect::<Vec<_>>().join("\n") }

fn usual(spot: &u8) -> bool { *spot == 0 }

/// The turns that look otherwise than they did.
fn relooked(first: usize, old: &[Turn], new: &[Turn]) -> Option<(usize, usize)> {
    if old.len() != new.len() { return (!new.is_empty()).then(|| (first, first + new.len() - 1)) }
    let other = |i: &usize| old[*i].looks != new[*i].looks || old[*i].spot != new[*i].spot || old[*i].text != new[*i].text;
    Some((first + (0..new.len()).find(other)?, first + (0..new.len()).rev().find(other)?))
}

/// The smallest change that makes `new` of `old`, which starts at `start`.
fn difference(start: usize, old: &str, new: &str) -> Change {
    let (a, b): (Vec<char>, Vec<char>) = (old.chars().collect(), new.chars().collect());
    let head = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
    let tail = a[head..].iter().rev().zip(b[head..].iter().rev()).take_while(|(x, y)| x == y).count();
    Change { at: start + head, removed: a.len() - head - tail, inserted: b[head..b.len() - tail].iter().collect(), cursor: 0, looks: None }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn turns_heard_after_a_merge_follow_their_voice_when_it_is_undone() {
        let mut d = Doc::default();
        let hear = |d: &mut Doc, v: usize| { d.hear(Turn::heard(Some(v), "", &[("ja".into(), 0.0, 9.0, 1.0)]), |n| format!("Speaker {n}")); };
        hear(&mut d, 0);
        hear(&mut d, 1);
        d.rename_speaker(1, "Speaker 1", 0);
        hear(&mut d, 1);
        hear(&mut d, 1);
        d.set_speaker(3..=3, Some(0), 0);
        let who = |d: &Doc| d.turns.iter().map(|t| t.speaker.unwrap()).collect::<Vec<_>>();
        assert_eq!(who(&d), [0, 0, 0, 0]);
        d.undo();
        assert_eq!(who(&d), [0, 1, 1, 1]);
        d.redo();
        assert_eq!(who(&d), [0, 0, 0, 0]);
        d.undo();
        d.set_speaker(3..=3, Some(0), 0);
        assert_eq!(who(&d), [0, 1, 1, 0], "what the user said stays");
        assert_eq!(d.so_far(), "0:0.000-9.000,0.000-9.000;1:0.000-9.000,0.000-9.000");
    }

    #[test]
    fn a_known_voice_gets_its_name_and_one_heard_before_keeps_what_it_has() {
        let mut d = Doc::default();
        let n = |n: usize| format!("Speaker {n}");
        assert_eq!(d.voice(0, n), 0);
        d.rename_speaker(0, "Per", 0);
        assert_eq!(d.known([(0, "Kari".to_string()), (1, "Ola".to_string()), (3, "Per".to_string())].into()), ["Ola", "Per"]);
        let who: Vec<String> = (0..4).map(|v| { let i = d.voice(v, n); d.speakers[i].name.clone() }).collect();
        assert_eq!(who, ["Per", "Ola", "Speaker 3", "Per"]);
    }

    fn said(speaker: usize, from: f64, text: &str) -> Turn {
        let words: Vec<_> = text.split(' ').enumerate().map(|(i, w)| (w.to_string(), from + i as f64, from + i as f64 + 0.8, 0.5)).collect();
        Turn::heard(Some(speaker), "en", &words)
    }
    fn doc() -> Doc {
        Doc::new(vec![Speaker::from("Speaker 1"), Speaker::from("Speaker 2")],
            vec![said(0, 0.0, "we met in tromso last year"), said(1, 10.0, "yes it was cold")])
    }
    fn times(t: &Turn) -> Vec<(String, f64, f64)> { t.words.iter().map(|w| (t.word(w).to_string(), w.start, w.end)).collect() }
    /// Words are where the text has them, in order, and never overlap in time.
    fn sound(d: &Doc) {
        for t in &d.turns {
            assert_eq!(t.words.iter().map(|w| (w.at, w.len)).collect::<Vec<_>>(), split(&t.text), "in {:?}", t.text);
            for p in t.words.windows(2) { assert!(p[0].end <= p[1].start + 1e-9, "{p:?} in {:?}", t.text) }
            for w in &t.words { assert!(w.start <= w.end, "{w:?}") }
        }
    }
    /// Do an edit in the document and in a plain text beside it: the change returned must give the same.
    fn apply(text: &str, c: &Change) -> String { format!("{}{}{}", cut(text, 0, c.at), c.inserted, cut(text, c.at + c.removed, chars(text))) }

    #[test]
    fn a_corrected_word_keeps_its_time_and_so_does_every_other() {
        let mut d = doc();
        d.edit(10, 6, "Tromsø");
        assert_eq!(d.turns[0].text, "we met in Tromsø last year");
        assert_eq!(times(&d.turns[0])[2..5], [("in".into(), 2.0, 2.8), ("Tromsø".into(), 3.0, 3.8), ("last".into(), 4.0, 4.8)]);
        assert_eq!(d.turns[0].words[3].sure, 1.0);
        assert_eq!(d.turns[0].words[2].sure, 0.5);
        sound(&d);
    }

    #[test]
    fn typing_letter_by_letter_ends_where_replacing_at_once_does() {
        let mut d = doc();
        d.edit(10, 6, "");
        for (i, c) in "Tromsø".chars().enumerate() { d.edit(10 + i, 0, &c.to_string()); }
        assert_eq!(d.turns[0].text, "we met in Tromsø last year");
        let w = &d.turns[0].words[3];
        assert_eq!((w.start, w.end), (3.0, 3.8), "the time of the word that was deleted");
        sound(&d);
        // The run of typing is one step, the deletion another.
        d.undo();
        assert_eq!(d.turns[0].text, "we met in  last year");
        d.undo();
        assert_eq!(d.turns[0], doc().turns[0]);
    }

    #[test]
    fn letters_that_come_together_are_undone_as_if_one_by_one() {
        let after = |parts: &[&str]| {
            let mut d = doc();
            d.edit(16, 0, "\n");
            let mut at = 17;
            for part in parts {
                let (text, c) = (d.text(), d.typed(at, 0, part));
                assert_eq!(apply(&text, &c), d.text());
                at += part.chars().count();
                assert_eq!(c.cursor, at);
            }
            sound(&d);
            let mut seen = vec![d.text()];
            while d.undo().is_some() { seen.push(d.text()) }
            seen
        };
        let slow = after(&["N", "e", "w", " ", "w", "o", "r", "d", "s"]);
        assert_eq!(slow.len(), 4, "a word, a word, and the turn cut in two: {slow:?}");
        assert_eq!(after(&["N", "ew w", "ords"]), slow);
        assert_eq!(after(&["New words"]), slow);
    }

    #[test]
    fn two_words_for_one_share_its_time() {
        let mut d = doc();
        d.edit(10, 6, "northern Norway");
        let t = times(&d.turns[0]);
        assert_eq!((t[3].0.as_str(), t[3].1), ("northern", 3.0));
        assert_eq!((t[4].0.as_str(), t[4].2), ("Norway", 3.8));
        assert_eq!(t[3].2, t[4].1);
        sound(&d);
    }

    #[test]
    fn enter_makes_two_turns_and_backspace_makes_them_one_again() {
        let mut d = doc();
        let text = d.text();
        let c = d.edit(16, 0, "\n");
        assert_eq!(d.text(), "we met in tromso\nlast year\nyes it was cold");
        assert_eq!(apply(&text, &c), d.text());
        assert_eq!(c.cursor, 17);
        assert_eq!((d.turns[1].speaker, d.turns[1].starts()), (Some(0), 4.0));
        sound(&d);
        let text = d.text();
        let c = d.edit(16, 1, "");
        assert_eq!(apply(&text, &c), d.text());
        assert_eq!(d.turns, doc().turns);
        assert_eq!(c.cursor, 16);
    }

    #[test]
    fn a_word_cut_in_two_is_two_words_with_a_part_of_the_time_each() {
        let mut d = doc();
        d.edit(13, 0, "\n");
        assert_eq!(d.turns[0].text, "we met in tro");
        assert_eq!(d.turns[1].text, "mso last year");
        assert!((d.turns[0].ends() - 3.4).abs() < 1e-9 && (d.turns[1].starts() - 3.4).abs() < 1e-9);
        sound(&d);
    }

    #[test]
    fn deleting_across_turns_joins_what_is_left() {
        let mut d = doc();
        let text = d.text();
        let c = d.edit(17, 17, "");
        assert_eq!(d.turns.len(), 1);
        assert_eq!(apply(&text, &c), d.text());
        sound(&d);
        d.undo();
        assert_eq!(d.turns, doc().turns);
    }

    #[test]
    fn a_name_somebody_has_already_makes_them_one_person_and_can_be_undone() {
        let mut d = doc();
        d.rename_speaker(1, "Kari", 0);
        assert_eq!(d.speakers[1].name, "Kari");
        d.rename_speaker(0, "kari", 0);
        assert!(d.turns.iter().all(|t| t.speaker == Some(1)));
        d.undo();
        assert_eq!(d.turns[0].speaker, Some(0));
        d.undo();
        assert_eq!(d.speakers[1].name, "Speaker 2");
        d.redo();
        assert_eq!(d.speakers[1].name, "Kari");
    }

    #[test]
    fn replacing_everywhere_is_one_step_and_keeps_the_times() {
        let mut d = Doc::new(vec![], vec![said(0, 0.0, "nav said nav would"), said(0, 9.0, "ask nav")]);
        let c = d.replace_all(&[(0, 3), (9, 3), (23, 3)], "NAV", 5);
        assert_eq!(d.text(), "NAV said NAV would\nask NAV");
        assert_eq!(c.cursor, 5);
        assert_eq!(d.turns[1].words[1].start, 10.0);
        sound(&d);
        d.undo();
        assert_eq!(d.text(), "nav said nav would\nask nav");
    }

    #[test]
    fn the_sound_and_the_text_find_each_other() {
        let d = doc();
        assert_eq!(d.word_at_time(3.5), Some((0, 3)));
        assert_eq!(d.word_at_time(9.9), Some((0, 5)), "in a pause, the last word said");
        assert_eq!(d.word_at_time(10.0), Some((1, 0)));
        assert_eq!(Doc::default().word_at_time(1.0), None);
        assert_eq!(d.time_at(11), 3.0);
        assert_eq!(d.time_at(d.offset(1)), 10.0);
        assert_eq!(d.span(1, 1), Some((31, 2)));
    }

    /// Ten thousand edits of every kind, at random: the editor's copy never drifts from the
    /// document, times stay in order, and undoing everything gives back the first text.
    #[test]
    fn whatever_is_done_the_editor_and_the_transcript_agree() {
        let mut seed = 7u64;
        let mut next = |n: usize| { seed ^= seed << 13; seed ^= seed >> 7; seed ^= seed << 17; (seed % n.max(1) as u64) as usize };
        let pieces = ["a", "å", " ", "\n", "Bodø ", "to ord", "x\ny z", "", "  ", "🙂", "\n\n"];
        for _ in 0..200 {
            let mut d = doc();
            let (first, mut text) = (d.turns.clone(), d.text());
            for _ in 0..50 {
                let n = chars(&text);
                let change = match next(12) {
                    0 => d.undo(), 1 => d.redo(),
                    _ => { let at = next(n + 1); let gone = if next(2) == 0 { 0 } else { next((n - at).min(12) + 1) }; Some(d.edit(at, gone, pieces[next(pieces.len())])) }
                };
                if let Some(c) = change { text = apply(&text, &c); assert!(c.cursor <= chars(&text)) }
                assert_eq!(text, d.text());
                sound(&d);
            }
            while let Some(c) = d.undo() { text = apply(&text, &c) }
            assert_eq!((d.turns, text), (first.clone(), joined(&first)));
        }
    }

    #[test]
    fn a_written_time_points_at_the_word_it_was_written_for() {
        let words: Vec<_> = [("det?", 68.1, 69.0), ("Den", 69.9, 70.1), ("er", 70.1, 70.3)].iter().map(|(w, a, b)| (w.to_string(), *a, *b, 1.0)).collect();
        let d = Doc::new(vec![], vec![Turn::heard(None, "", &words[..1]), Turn::heard(None, "", &words[1..])]);
        assert_eq!((d.word_from(69.0), d.word_from(68.0), d.word_from(70.0)), (Some((1, 0)), Some((0, 0)), Some((1, 1))));
        assert_eq!(d.word_from(500.0), d.word_at_time(500.0));
    }

    #[test]
        fn whatever_is_done_while_it_listens_the_text_and_the_changes_agree() {
            use crate::find;
            let name = |n: usize| format!("Speaker {n}");
            let turn = |speaker: usize, text: &str, at: f64| Turn::heard(Some(speaker), "", &text.split(' ').enumerate().map(|(i, w)| (w.to_string(), at + i as f64 * 0.5, at + i as f64 * 0.5 + 0.4, 0.9)).collect::<Vec<_>>());
        let mut seed = 99u64;
        let mut next = |n: usize| { seed ^= seed << 13; seed ^= seed >> 7; seed ^= seed << 17; (seed % n.max(1) as u64) as usize };
        let pieces = ["a", "å", " ", "\n", "Bodø ", "x\ny z", "", "  ", "🙂", "\n\n", "\r\n", "\u{a0}", "\u{2029}"];
        for _ in 0..600 {
            let mut d = Doc::default(); let mut text = String::new(); let mut heard: Vec<String> = vec![]; let mut edited_empty = false;
            for k in 0..60 {
                let n = text.chars().count();
                let c = match next(14) {
                    0|1 => d.undo(), 2 => d.redo(),
                    3|4 => { let t = turn(next(4), "hei der du", k as f64*10.0); heard.push(t.text.clone()); Some(d.hear(t, name)) }
                    5 => { let s = d.speakers.len(); Some(d.rename_speaker(next(s+1), ["Kari","Speaker 1","Ola"][next(3)], 0)) }
                    6 => { let s = d.speaker_named(["Per","kari"][next(2)]); let a = next(d.turns.len()+1); let b = a + next(3); Some(d.set_speaker(a..=b, Some(s), 0)) }
                    7 => { let m = find::find(&d, ["e","hei","a"][next(3)], false, false); Some(d.replace_all(&m, ["", "XX", "to ord"][next(3)], 0)) }
                    _ => { if d.turns.is_empty() { edited_empty = true } let at = next(n+1); let gone = if next(2)==0 {0} else {next((n-at).min(12)+1)}; Some(d.edit(at, gone, pieces[next(pieces.len())])) }
                };
                if let Some(c) = c { let v: Vec<char> = text.chars().collect(); assert!(c.at + c.removed <= v.len(), "{c:?}");
                    text = v[..c.at].iter().collect::<String>() + &c.inserted + &v[c.at+c.removed..].iter().collect::<String>(); }
                assert_eq!(text, d.text());
                for t in &d.turns { for w in &t.words { assert!(w.at + w.len <= t.len()); assert!(w.start <= w.end) } for p in t.words.windows(2) { assert!(p[0].at+p[0].len < p[1].at && p[0].end <= p[1].start + 1e-9) } if let Some(s) = t.speaker { assert!(s < d.speakers.len()) } }
            }
            while d.undo().is_some() {}
            let want = heard.join("\n");
            let got = d.text(); let got = if edited_empty { got.trim_start_matches('\n').to_string() } else { got };
            assert_eq!(got, want);
        }
    }

    #[test]
    fn styles_stay_on_their_letters() {
        let mut d = Doc::new(vec![], vec![Turn::heard(None, "", &[("Hei".into(), 0.0, 1.0, 0.2), ("på".into(), 1.0, 2.0, 1.0), ("deg.".into(), 2.0, 3.0, 1.0)]), Turn::heard(None, "", &[("Ja".into(), 4.0, 5.0, 1.0)])]);
        // What is styled, as text.
        let bold = |d: &Doc| d.turns.iter().flat_map(|t| t.looks.iter().map(|l| format!("{}:{}", l.style.id(), cut(&t.text, l.at, l.at + l.len)))).collect::<Vec<_>>().join("|");
        d.style(4, 6, Some(Style::Bold), 6);
        assert_eq!((bold(&d), d.turns[0].words[0].sure), ("bold:på".into(), 0.2));
        d.edit(0, 0, "Å ");
        d.edit(d.len_of(0), 0, " Da.");
        assert_eq!(bold(&d), "bold:på");
        // Letters in it and written on to it belong to it; a new word after it does not; what takes its place does.
        d.edit(7, 0, "h"); d.edit(9, 0, "x");
        assert_eq!(bold(&d), "bold:phåx");
        d.edit(10, 0, " nå");
        d.replace_all(&[(6, 4)], "hos", 0);
        assert_eq!((bold(&d), d.turns[0].text.as_str()), ("bold:hos".into(), "Å Hei hos nå deg. Da."));
        // Cut in two, and joined again.
        d.edit(7, 0, "\n");
        assert_eq!((bold(&d), d.turns.len()), ("bold:h|bold:os".into(), 3));
        d.undo();
        assert_eq!(bold(&d), "bold:hos");
        d.edit(d.len_of(0), 1, "");
        assert_eq!((bold(&d), d.turns.len()), ("bold:hos".into(), 1));
        d.edit(5, 5, " ");
        assert_eq!(bold(&d), "");
        while d.undo().is_some() {}
        assert_eq!((bold(&d), d.text()), (String::new(), "Hei på deg.\nJa".into()));
    }

    #[test]
    fn a_place_on_the_picture_follows_its_turn() {
        let mut d = Doc::new(vec![], ["En", "to", "tre"].map(|t| Turn::heard(None, "", &[(t.into(), 0.0, 1.0, 1.0)])).to_vec());
        let spots = |d: &Doc| d.turns.iter().map(|t| t.spot).collect::<Vec<_>>();
        assert_eq!(d.put(1..=2, 8, 3).looks, Some((1, 2)));
        d.edit(4, 0, "\n");
        assert_eq!(spots(&d), [0, 8, 8, 8]);
        d.put(0..=0, 2, 0);
        assert!(!serde_json::to_string(&d.turns[0]).unwrap().contains("spot"));
        d.undo();
        d.undo();
        assert_eq!(spots(&d), [0, 0, 0]);
        assert_eq!(Doc::default().put(0..=0, 8, 0).looks, None);
    }

    #[test]
    fn several_lines_put_in_touch_nothing_beside_them() {
        let doc = || {
            let mut d = Doc::new(vec![], vec![Turn::heard(Some(0), "", &[("one".into(), 0.0, 1.0, 0.1), ("two".into(), 5.0, 6.0, 0.2), ("three".into(), 8.0, 9.0, 0.3)]), Turn::heard(Some(1), "", &[("x".into(), 100.0, 101.0, 0.1), ("y".into(), 103.0, 104.0, 0.2)])]);
            d.style(4, 7, Some(Style::Bold), 0);
            d
        };
        let was: Vec<Word> = doc().turns.iter().flat_map(|t| t.words.clone()).collect();
        for (at, new, text) in [
            (3, "four five\nOne here", "onefour five\nOne here two three\nx y"), (4, "four five\nOne here ", "one four five\nOne here two three\nx y"), (14, "Ja\n", "one two three\nJa\nx y"),
            (14, "a b\nc d\n", "one two three\na b\nc d\nx y"), (13, "\nJa", "one two three\nJa\nx y"), (3, "\n", "one\ntwo three\nx y"), (4, "\n", "one\ntwo three\nx y"),
        ] {
            let mut d = doc();
            d.edit(at, 0, new);
            assert_eq!(d.text(), text, "{at} {new:?}");
            let now: Vec<&Word> = d.turns.iter().flat_map(|t| &t.words).collect();
            for w in was.iter().filter(|w| !(at == 3 && new.starts_with("four") && w.start == 0.0)) { assert!(now.iter().any(|n| (n.start, n.end, n.sure, n.len) == (w.start, w.end, w.sure, w.len)), "{at} {new:?} {w:?} {now:?}") }
            assert!(d.turns.windows(2).all(|t| t[0].ends() <= t[1].starts()), "{at} {new:?}");
            let bold: Vec<&str> = d.turns.iter().flat_map(|t| t.looks.iter().map(|l| cut(&t.text, l.at, l.at + l.len))).collect();
            assert_eq!(bold, ["two"], "{at} {new:?}");
        }
        let mut d = Doc::new(vec![], vec![Turn::heard(None, "", &[("straße".into(), 0.0, 1.0, 0.1), ("fett".into(), 1.0, 2.0, 0.1), ("rot".into(), 2.0, 3.0, 0.1)])]);
        d.style(7, 11, Some(Style::Bold), 0);
        d.edit(0, 15, "STRASSE FETT ROT");
        let l = &d.turns[0].looks[0];
        assert_eq!((d.turns[0].looks.len(), cut(&d.turns[0].text, l.at, l.at + l.len)), (1, "FETT"));
    }

    #[test]
    fn the_same_style_again_takes_it_away_and_nothing_selected_is_the_word_there() {
        let mut d = Doc::new(vec![], ["En to", "tre", "fire"].map(|t| Turn::heard(None, "", &[(t.split(' ').next().unwrap().into(), 0.0, 1.0, 1.0)])).to_vec());
        let looks = |d: &Doc| d.turns.iter().map(|t| t.looks.iter().map(|l| (l.at, l.len, l.style.id())).collect::<Vec<_>>()).collect::<Vec<_>>();
        let c = d.style(4, 4, Some(Style::Yellow), 4);
        assert_eq!((looks(&d), c.looks, c.removed, c.inserted), (vec![vec![], vec![(0, 3, "yellow")], vec![]], Some((1, 1)), 0, String::new()));
        // Over several turns; one colour takes the place of another.
        d.style(1, 5, Some(Style::Green), 1);
        assert_eq!(looks(&d), [vec![(1, 1, "green")], vec![(2, 1, "yellow"), (0, 2, "green")], vec![]]);
        d.style(1, 5, Some(Style::Green), 1);
        assert_eq!(looks(&d), [vec![], vec![(2, 1, "yellow")], vec![]]);
        assert_eq!(d.undo().unwrap().looks, Some((0, 1)));
        d.style(0, 11, None, 0);
        assert_eq!(looks(&d), [vec![], vec![], vec![]] as [Vec<(usize, usize, &str)>; 3]);
        // Between two signs there is no word.
        let mut d = Doc::new(vec![], vec![Turn::heard(None, "", &[("Hei, ".into(), 0.0, 1.0, 1.0), ("Ola-Per! !".into(), 1.0, 2.0, 1.0)])]);
        d.style(3, 3, Some(Style::Bold), 3);
        d.style(8, 8, Some(Style::Italic), 8);
        let had = looks(&d);
        let last = d.turns[0].len() - 1;
        assert_eq!((had[0].iter().map(|l| l.1).collect::<Vec<_>>(), d.style(last, last, Some(Style::Bold), 0).looks), (vec![3, 7], None), "{had:?} {}", d.text());
        assert_eq!(Doc::default().style(0, 5, None, 0).looks, None);
    }

    impl Doc { fn len_of(&self, turn: usize) -> usize { self.offset(turn) + self.turns[turn].len() } }
}
