//! Editing with the keys as in VS Code, Vim or Emacs.
//!
//! A window gives the key, the text and what is selected, and is told what to do.  Nothing here changes the text or knows
//! about a screen, so every app has the same keys.  A line is a turn.
use crate::{keys::Key, Change, Doc};
use serde::{Deserialize, Serialize};
use std::cell::RefCell;

/// Whose keys.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Keys { #[default] Vscode, Vim, Emacs }
impl Keys {
    pub const ALL: [(Keys, &'static str); 3] = [(Keys::Vscode, "VS Code"), (Keys::Vim, "Vim"), (Keys::Emacs, "Emacs")];
}

/// What the window is to do, in this order.  The edits of one key press are one step to undo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Do {
    /// Put the cursor at the second, with the text from the first selected; no further than the text goes, as spaces are tidied where a turn is split.
    Select(usize, usize),
    /// Take out so many letters at a place, and put these in.  The cursor goes where the change says.
    Edit(usize, usize, String),
    Copy(String),
    /// Get what is on the clipboard and ask [`Hands::paste`] what to do with it.  Whether it goes after the cursor, and how many times.
    Paste(bool, usize),
    /// One of the app's own commands.
    Run(&'static str),
    /// So many rows down on the screen, or up, and whether the text on the way is selected.
    Rows(i32, bool),
    /// So many halves of what is in sight.
    Halves(i32, bool),
    /// Look for this, and go to the next one or the one before.
    Find(String, bool),
    /// Have the cursor in the middle of what is in sight.
    Middle,
}

/// The commands that only edit text or move in it.  They have no place in the palette, and can have keys like any other.
pub const COMMANDS: &[&str] = &["letter-back", "letter-on", "word-back", "word-on", "row-up", "row-down", "sentence-back", "sentence-on", "turn-start", "turn-end",
    "text-start", "text-end", "page-up", "page-down", "delete-back", "delete-on", "delete-word-back", "delete-word-on", "delete-rest", "delete-turn", "select-turn",
    "select-all", "mark", "swap-mark", "cancel", "cut", "copy", "paste", "paste-older", "capital", "upper", "lower", "swap-letters", "middle", "nothing"];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Mode { #[default] Insert, Normal, Visual, Lines }

type Place = (usize, usize);

#[derive(Debug, Default)]
pub struct Hands {
    keys: Keys,
    mode: Mode,
    /// What has been pressed of a command that is not whole yet.
    typed: Vec<char>,
    /// The column that going up and down keeps to.
    want: Option<usize>,
    /// The ends of what is selected in visual, both of them in it; and how the window was told to show it.
    ends: (usize, usize), shown: (usize, usize),
    /// What was deleted or copied last, and whether it is whole turns.
    kept: (String, bool),
    /// The last `f` or `t` with its letter.
    sought: Option<(char, char)>,
    /// The last change, to be done again: its keys, and what was typed after them.
    last: Option<(Vec<char>, String)>,
    typing: Option<Typing>,
    /// Emacs: the mark, what has been killed, whether the last command killed, and what was yanked last: where, how long, and which.
    mark: Option<usize>, ring: Vec<String>, killed: bool, yanked: Option<(usize, usize, usize)>,
    pub places: Places,
}

/// Going on in insert: from where, how long the text and how many steps there were, how many times it is to be, and the keys that led there.
#[derive(Debug)]
struct Typing { at: usize, long: usize, steps: usize, times: usize, keys: Vec<char> }

/// Why there is nothing to do: more keys are to come, or it is no command.
enum Stop { More, No }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Kind { Upto, With, Lines }
struct Went { to: Place, kind: Kind }

struct Read<'a> { keys: &'a [char], i: usize }
impl Read<'_> {
    fn peek(&self) -> Result<char, Stop> { self.keys.get(self.i).copied().ok_or(Stop::More) }
    fn next(&mut self) -> Result<char, Stop> { let c = self.peek()?; self.i += 1; Ok(c) }
    /// A count.  "0" is a movement of its own.
    fn number(&mut self) -> Option<usize> {
        let mut n = None;
        while let Some(d) = self.keys.get(self.i).and_then(|c| c.to_digit(10)).filter(|d| *d > 0 || n.is_some()) { n = Some((n.unwrap_or(0) * 10 + d as usize).min(99_999)); self.i += 1 }
        n
    }
}

/// The text, by turn and letter.
struct View<'a> { doc: &'a Doc, line: RefCell<Option<(usize, std::rc::Rc<Vec<char>>)>> }
#[derive(Clone, Copy, PartialEq, Eq)]
enum Class { Space, Empty, Word, Sign }

impl<'a> View<'a> {
    fn new(doc: &'a Doc) -> Self { View { doc, line: RefCell::default() } }
    fn lines(&self) -> usize { self.doc.turns.len().max(1) }
    fn line(&self, i: usize) -> std::rc::Rc<Vec<char>> {
        if let Some((n, l)) = &*self.line.borrow() { if *n == i { return l.clone() } }
        let l: std::rc::Rc<Vec<char>> = std::rc::Rc::new(self.doc.turns.get(i).map(|t| t.text.chars().collect()).unwrap_or_default());
        *self.line.borrow_mut() = Some((i, l.clone()));
        l
    }
    fn len(&self, i: usize) -> usize { self.line(i).len() }
    fn flat(&self, p: Place) -> usize { self.doc.offset(p.0) + p.1 }
    fn end(&self) -> Place { let l = self.lines() - 1; (l, self.len(l)) }
    fn on(&self, (l, c): Place) -> Option<Place> { if c < self.len(l) { Some((l, c + 1)) } else if l + 1 < self.lines() { Some((l + 1, 0)) } else { None } }
    fn back(&self, (l, c): Place) -> Option<Place> { if c > 0 { Some((l, c - 1)) } else if l > 0 { Some((l - 1, self.len(l - 1))) } else { None } }
    /// Whole: a word is all there is between spaces.
    fn class(&self, (l, c): Place, whole: bool) -> Class {
        let line = self.line(l);
        match line.get(c) {
            None if line.is_empty() => Class::Empty,
            None => Class::Space,
            Some(x) if x.is_whitespace() => Class::Space,
            Some(x) if whole || x.is_alphanumeric() || *x == '_' => Class::Word,
            Some(_) => Class::Sign,
        }
    }
    fn next_word(&self, mut p: Place, whole: bool) -> Place {
        let was = self.class(p, whole);
        if was == Class::Empty { match self.on(p) { Some(q) => p = q, None => return p } }
        else if was != Class::Space { while self.class(p, whole) == was { match self.on(p) { Some(q) => p = q, None => return p } } }
        while self.class(p, whole) == Class::Space { match self.on(p) { Some(q) => p = q, None => return p } }
        p
    }
    fn word_end(&self, p: Place, whole: bool) -> Place {
        let Some(mut p) = self.on(p) else { return p };
        while matches!(self.class(p, whole), Class::Space | Class::Empty) { match self.on(p) { Some(q) => p = q, None => return p } }
        let is = self.class(p, whole);
        while let Some(q) = self.on(p).filter(|q| self.class(*q, whole) == is) { p = q }
        p
    }
    fn word_start(&self, p: Place, whole: bool) -> Place {
        let Some(mut p) = self.back(p) else { return p };
        while self.class(p, whole) == Class::Space { match self.back(p) { Some(q) => p = q, None => return p } }
        let is = self.class(p, whole);
        if is == Class::Empty { return p }
        while let Some(q) = self.back(p).filter(|q| self.class(*q, whole) == is) { p = q }
        p
    }
    fn last_word_end(&self, mut p: Place, whole: bool) -> Place {
        let was = self.class(p, whole);
        if !matches!(was, Class::Space | Class::Empty) { while self.class(p, whole) == was { match self.back(p) { Some(q) => p = q, None => return p } } }
        else if was == Class::Empty { match self.back(p) { Some(q) => p = q, None => return p } }
        while self.class(p, whole) == Class::Space { match self.back(p) { Some(q) => p = q, None => return p } }
        p
    }
    /// Where the sentences of a turn begin.
    fn sentences(&self, l: usize) -> Vec<usize> {
        let line = self.line(l);
        let (mut all, mut ended) = (vec![0], false);
        for (i, c) in line.iter().enumerate() {
            if matches!(c, '.' | '?' | '!' | '…') { ended = true }
            else if ended && c.is_whitespace() { if line.get(i + 1).is_some_and(|n| !n.is_whitespace()) { all.push(i + 1); ended = false } }
            else if !matches!(c, '"' | '”' | '»' | ')' | '\'') { ended = false }
        }
        all
    }
    fn next_sentence(&self, (l, c): Place) -> Place {
        if let Some(s) = self.sentences(l).into_iter().find(|s| *s > c) { return (l, s) }
        if l + 1 < self.lines() { (l + 1, 0) } else { self.end() }
    }
    fn sentence_start(&self, (l, c): Place) -> Place {
        if let Some(s) = self.sentences(l).into_iter().rev().find(|s| *s < c) { return (l, s) }
        if l > 0 { (l - 1, *self.sentences(l - 1).last().unwrap_or(&0)) } else { (0, 0) }
    }
    fn first_letter(&self, l: usize) -> Place { (l, self.line(l).iter().position(|c| !c.is_whitespace()).unwrap_or(0)) }

    /// A word, sentence, turn, or what is between quotes or brackets.  `around`: with its space, or its signs.  From, up to, and whether it is whole turns.
    fn object(&self, (l, c): Place, what: char, around: bool, n: usize) -> Option<(Place, Place, bool)> {
        let line = self.line(l);
        let space = |i: usize| line.get(i).is_some_and(|c| c.is_whitespace());
        Some(match what {
            'w' | 'W' => {
                if line.is_empty() { return Some(((l, 0), (l, 0), false)) }
                let same = |a: usize, b: usize| self.class((l, a), what == 'W') == self.class((l, b), what == 'W');
                let c = c.min(line.len() - 1);
                let (mut a, mut z) = (c, c + 1);
                while a > 0 && same(a - 1, c) { a -= 1 }
                while z < line.len() && same(z, c) { z += 1 }
                for _ in 1..n { let from = z; while z < line.len() && same(z, from) { z += 1 } }
                if around {
                    let was = z;
                    if space(c) { let from = z; while z < line.len() && same(z, from) { z += 1 } } else { while space(z) { z += 1 } }
                    if z == was { while a > 0 && space(a - 1) { a -= 1 } }
                }
                ((l, a), (l, z), false)
            }
            's' => {
                let starts = self.sentences(l);
                let i = starts.iter().rposition(|s| *s <= c).unwrap_or(0);
                let mut z = starts.get(i + n).copied().unwrap_or(line.len());
                let mut a = starts[i];
                if !around { while z > a && space(z - 1) { z -= 1 } } else if z == line.len() { while a > 0 && space(a - 1) { a -= 1 } }
                ((l, a), (l, z), false)
            }
            'p' | 't' => ((l, 0), ((l + n - 1).min(self.lines() - 1), 0), true),
            '"' | '\'' | '`' | '”' => {
                let all: Vec<usize> = line.iter().enumerate().filter(|(_, x)| **x == what || (what == '"' && matches!(x, '“' | '”'))).map(|(i, _)| i).collect();
                let two = all.chunks(2).find(|p| p.len() == 2 && p[1] >= c)?;
                if around { ((l, two[0]), (l, two[1] + 1), false) } else { ((l, two[0] + 1), (l, two[1]), false) }
            }
            _ => {
                let (open, close) = *[('(', ')'), ('[', ']'), ('{', '}'), ('<', '>'), ('«', '»')].iter().find(|p| p.0 == what || p.1 == what || (what == 'b' && p.0 == '('))?;
                let mut deep = 0;
                let a = (0..=c.min(line.len().checked_sub(1)?)).rev().find(|&i| { if line[i] == close && i != c { deep += 1 } if line[i] == open { deep -= 1 } deep < 0 })?;
                let mut deep = 0;
                let z = (a..line.len()).find(|&i| { if line[i] == open { deep += 1 } if line[i] == close { deep -= 1 } deep == 0 })?;
                if around { ((l, a), (l, z + 1), false) } else { ((l, a + 1), (l, z), false) }
            }
        })
    }
}

fn cased(how: char, text: &str) -> String {
    match how {
        'U' => text.to_uppercase(),
        'u' => text.to_lowercase(),
        _ => text.chars().flat_map(|c| if c.is_uppercase() { c.to_lowercase().collect::<Vec<_>>() } else { c.to_uppercase().collect() }).collect(),
    }
}
fn chars(s: &str) -> usize { s.chars().count() }

impl Hands {
    pub fn new(keys: Keys) -> Hands { Hands { keys, mode: if keys == Keys::Vim { Mode::Normal } else { Mode::Insert }, ..Hands::default() } }
    pub fn keys(&self) -> Keys { self.keys }
    /// Whether letters are commands, which a block for a cursor shows.
    pub fn block(&self) -> bool { self.mode != Mode::Insert }
    /// Whether a command is half pressed.
    pub fn waits(&self) -> bool { !self.typed.is_empty() }

    /// The text has changed: what is remembered of it moves along.
    pub fn changed(&mut self, c: &Change) {
        self.places.changed(c);
        if self.yanked.is_some_and(|y| c.at != y.0) { self.yanked = None }
        self.mark = None;
    }

    /// All of it has been done.  Where the cursor belongs, if not here: outside insert it is on a letter, and not after the last one.
    pub fn rest(&mut self, doc: &Doc, selected: (usize, usize)) -> Option<usize> {
        if let Some(t) = self.typing.as_mut().filter(|t| t.long == usize::MAX) { (t.at, t.long) = (selected.1, length(doc)) }
        if self.mode != Mode::Normal || selected.0 != selected.1 { return None }
        let (turn, c) = doc.place(selected.1);
        (c > 0 && c == doc.turns.get(turn)?.len()).then(|| selected.1 - 1)
    }

    /// Where the cursor goes when this was undone or redone.  In Vim that is where it begins, and for whole turns the first of them.
    pub fn undone(&self, c: &Change) -> usize { if self.block() { c.at + usize::from(c.inserted.starts_with('\n')) } else { c.cursor } }

    /// Vim: what a key does, or None when it is not Vim's.  `typed` is the letter it would write.  `selected`: from, and where the cursor is.
    pub fn press(&mut self, doc: &Doc, key: &Key, typed: Option<char>, selected: (usize, usize)) -> Option<Vec<Do>> {
        if self.keys != Keys::Vim { return None }
        let bare = !key.ctrl && !key.alt && !key.cmd;
        let escape = (bare && key.name == "escape") || (key.ctrl && !key.alt && key.name == "[");
        if self.mode == Mode::Insert { return escape.then(|| self.leave(doc, selected.1)) }
        self.follow(selected);
        let visual = self.mode != Mode::Normal;
        if escape {
            if !std::mem::take(&mut self.typed).is_empty() { return Some(vec![]) }
            if !visual { return None }
            self.mode = Mode::Normal;
            return Some(vec![Do::Select(self.ends.1, self.ends.1)]);
        }
        if key.alt || key.cmd { return None }
        if key.ctrl {
            let does = match key.name.as_str() {
                "r" => Do::Run("redo"),
                "d" => Do::Halves(1, visual), "u" => Do::Halves(-1, visual),
                "f" => Do::Halves(2, visual), "b" => Do::Halves(-2, visual),
                "o" => Do::Run("place-back"), "i" => Do::Run("place-on"),
                _ => return None,
            };
            let n = Read { keys: &std::mem::take(&mut self.typed), i: 0 }.number().unwrap_or(1).min(100);
            return Some(vec![does; n]);
        }
        let half = !self.typed.is_empty() && !self.typed.iter().all(char::is_ascii_digit);
        let mut keys: Vec<char> = match key.name.as_str() {
            // Shift with these selects, as the text does by itself.
            "left" | "right" | "up" | "down" | "home" | "end" if key.shift => return None,
            "left" | "backspace" => vec!['h'],
            "right" => vec!['l'],
            "up" if half => vec!['k'],
            "down" if half => vec!['j'],
            "up" => vec!['g', 'k'],
            "down" => vec!['g', 'j'],
            "home" => vec!['0'],
            "end" => vec!['$'],
            "enter" => vec!['+'],
            "delete" => vec!['x'],
            name if name != "space" && chars(name) > 1 => return None,
            _ => vec![typed?],
        };
        self.typed.append(&mut keys);
        let keys = self.typed.clone();
        match self.command(doc, selected.1, &keys, None) {
            Ok(does) => { self.typed.clear(); Some(does) }
            Err(Stop::More) => Some(vec![]),
            Err(Stop::No) => { self.typed.clear(); Some(vec![]) }
        }
    }

    /// The pointer, or the text itself, may have selected something else since.
    fn follow(&mut self, selected: (usize, usize)) {
        let (a, z) = selected;
        if a == z { if self.mode != Mode::Normal && self.shown != selected { self.mode = Mode::Normal } return }
        if self.mode != Mode::Normal && self.shown == selected { return }
        if self.mode == Mode::Normal { self.mode = Mode::Visual }
        self.ends = if a < z { (a, z - 1) } else { (a - 1, z) };
        self.shown = selected;
    }

    /// Out of insert.  What was typed there is one step to undo, and what `.` types again.
    fn leave(&mut self, doc: &Doc, at: usize) -> Vec<Do> {
        self.mode = Mode::Normal;
        self.want = None;
        let (turn, c) = doc.place(at);
        let left = if c > 0 { at - 1 } else { doc.offset(turn) };
        let Some(t) = self.typing.take() else { return vec![Do::Select(left, left)] };
        let long = length(doc);
        // Unless there was clicking about in between.
        let text = if at >= t.at && long >= t.long && long - t.long == at - t.at { doc.slice(t.at, at) } else { String::new() };
        let mut does = vec![];
        if t.times > 1 && !text.is_empty() { does.push(Do::Edit(at, 0, text.repeat(t.times - 1))) }
        self.last = Some((t.keys, text));
        does.push(if does.is_empty() { Do::Select(left, left) } else { let left = left + (at - t.at) * (t.times - 1); Do::Select(left, left) });
        does
    }
    /// How many steps there were before insert, when it has just been left: those since are one.
    pub fn steps_before(&self) -> Option<usize> { self.typing.as_ref().map(|t| t.steps) }

    /// Into insert at a place; or, when a change is done again, what was typed then.
    fn insert(&mut self, doc: &Doc, mut does: Vec<Do>, at: usize, times: usize, keys: &[char], again: Option<&str>) -> Vec<Do> {
        match again {
            Some(text) => {
                let text = text.repeat(times);
                let end = at + chars(&text).saturating_sub(1);
                if !text.is_empty() { does.push(Do::Edit(at, 0, text)) }
                does.push(Do::Select(end, end));
                self.mode = Mode::Normal;
            }
            None => {
                // After a new turn is made below, the change has put the cursor in it.
                if !matches!(does.last(), Some(Do::Edit(place, ..)) if *place < at) { does.push(Do::Select(at, at)) }
                self.mode = Mode::Insert;
                // Where it begins is known when this has been done: see `rest`.
                self.typing = Some(Typing { at, long: usize::MAX, steps: doc.steps(), times, keys: keys.to_vec() });
            }
        }
        does
    }

    fn keep(&mut self, text: String, lines: bool) -> Do {
        self.kept = (if lines { format!("{text}\n") } else { text }, lines);
        Do::Copy(self.kept.0.clone())
    }

    /// Show what is selected in visual.
    fn show(&mut self, v: &View) -> Vec<Do> {
        let (a, z) = self.ends;
        let all = v.flat(v.end());
        self.shown = if self.mode == Mode::Lines {
            let (first, last) = (v.doc.place(a.min(z)).0, v.doc.place(a.max(z)).0);
            let (top, foot) = (v.flat((first, 0)), v.flat((last, v.len(last))));
            if a <= z { (top, foot) } else { (foot, top) }
        } else if a <= z { (a, (z + 1).min(all)) } else { ((a + 1).min(all), z) };
        vec![Do::Select(self.shown.0, self.shown.1)]
    }

    fn command(&mut self, doc: &Doc, at: usize, keys: &[char], again: Option<&str>) -> Result<Vec<Do>, Stop> {
        let v = View::new(doc);
        let mut r = Read { keys, i: 0 };
        let mut count = r.number();
        // Everything is kept in one place, whatever register is named.
        if r.peek()? == '"' { r.next()?; r.next()?; count = count.or(r.number()) }
        if self.mode != Mode::Normal { return self.on_selected(&v, r, count) }
        let from = doc.place(at);
        let n = count.unwrap_or(1);
        let c = r.next()?;
        let here = Do::Select(at, at);
        // Short for an operator with a movement.
        let long: Option<[char; 2]> = match c { 'x' => Some(['d', 'l']), 'X' => Some(['d', 'h']), 's' => Some(['c', 'l']), 'D' => Some(['d', '$']), 'C' => Some(['c', '$']), 'S' => Some(['c', 'c']), 'Y' => Some(['y', 'y']), _ => None };
        let (mut o, op) = match (c, long) {
            (_, Some(long)) => (long, Some(long[0])),
            ('d' | 'c' | 'y', _) => ([c, ' '], Some(c)),
            ('g', _) if matches!(r.peek()?, 'u' | 'U' | '~') => { let c = r.next()?; ([c, ' '], Some(c)) }
            _ => ([c, ' '], None),
        };
        if let Some(op) = op {
            let short = [o[1]];
            let mut two = if long.is_some() { Read { keys: &short, i: 0 } } else { Read { keys, i: r.i } };
            let second = two.number();
            let count = if count.is_some() || second.is_some() { Some(n * second.unwrap_or(1)) } else { None };
            o[1] = two.peek()?;
            let (a, z, lines) = if o[1] == op { (from, ((from.0 + count.unwrap_or(1) - 1).min(v.lines() - 1), 0), true) }
                else if matches!(o[1], 'i' | 'a') { two.next()?; let what = two.next()?; v.object(from, what, o[1] == 'a', count.unwrap_or(1)).ok_or(Stop::No)? }
                else {
                    // Changing a word leaves the space after it.
                    let instead = match (op, o[1]) { ('c', 'w') if v.class(from, false) != Class::Space => Some('e'), ('c', 'W') if v.class(from, true) != Class::Space => Some('E'), _ => None };
                    let go = if let Some(e) = instead {
                        // The end of this word, also from its last letter.
                        let mut p = from;
                        for i in 0..count.unwrap_or(1) { let last = v.on(p).is_none_or(|q| v.class(q, e == 'E') != v.class(p, e == 'E')); if i > 0 || !last { p = v.word_end(p, e == 'E') } }
                        Went { to: p, kind: Kind::With }
                    } else { self.movement(&v, &mut two, from, count, true)? };
                    let (a, z) = if go.to < from { (go.to, from) } else { (from, go.to) };
                    match go.kind { Kind::Upto => (a, z, false), Kind::With => (a, (z.0, (z.1 + 1).min(v.len(z.0).max(z.1))), false), Kind::Lines => (a, z, true) }
                };
            let does = self.operate(&v, op, a, z, lines, at, keys, again);
            if !matches!(op, 'y' | 'c') { self.last = Some((keys.to_vec(), String::new())) }
            return Ok(does);
        }
        let last = |me: &mut Hands| me.last = Some((keys.to_vec(), String::new()));
        let (l, col) = from;
        Ok(match c {
            'i' => self.insert(doc, vec![], at, n, keys, again),
            'a' => self.insert(doc, vec![], v.flat((l, (col + 1).min(v.len(l)))), n, keys, again),
            'I' => self.insert(doc, vec![], v.flat(v.first_letter(l)), n, keys, again),
            'A' => self.insert(doc, vec![], v.flat((l, v.len(l))), n, keys, again),
            'o' => { let end = v.flat((l, v.len(l))); self.insert(doc, vec![Do::Edit(end, 0, "\n".into())], end + 1, 1, keys, again) }
            'O' => { let start = v.flat((l, 0)); self.insert(doc, vec![Do::Edit(start, 0, "\n".into())], start, 1, keys, again) }
            'v' | 'V' => { (self.mode, self.ends) = (if c == 'v' { Mode::Visual } else { Mode::Lines }, (at, at)); self.show(&v) }
            'u' => vec![Do::Run("undo"); n.min(1000)],
            '.' => {
                let Some((keys, text)) = self.last.clone() else { return Err(Stop::No) };
                // A new count takes the old one's place.
                let old = Read { keys: &keys, i: 0 }.number().map_or(0, |n| n.to_string().len());
                let keys: Vec<char> = match count { Some(n) => n.to_string().chars().chain(keys[old..].iter().copied()).collect(), None => keys };
                let does = self.command(doc, at, &keys, Some(&text));
                self.last = Some((keys, text));
                return does;
            }
            'r' => {
                let new = r.next()?;
                if col + n > v.len(l) { return Err(Stop::No) }
                last(self);
                vec![Do::Edit(at, n, new.to_string().repeat(n)), Do::Select(at + n - 1, at + n - 1)]
            }
            '~' => {
                let n = n.min(v.len(l) - col);
                last(self);
                vec![Do::Edit(at, n, cased('~', &doc.slice(at, at + n)))]
            }
            'J' => { last(self); joins(&v, l, n.max(2) - 1) }
            'p' | 'P' => { last(self); vec![Do::Paste(c == 'p', n)] }
            '/' | '?' => vec![Do::Run("find")],
            'n' => vec![Do::Run("find-next"); n.min(1000)],
            'N' => vec![Do::Run("find-back"); n.min(1000)],
            '*' | '#' => {
                let (a, z, _) = v.object(from, 'w', false, 1).filter(|o| v.class(o.0, false) == Class::Word).ok_or(Stop::No)?;
                vec![Do::Find(doc.slice(v.flat(a), v.flat(z)), c == '*')]
            }
            ':' => vec![Do::Run("palette")],
            'z' => match r.next()? { 'z' | '.' => vec![Do::Middle], _ => return Err(Stop::No) },
            'Z' => match r.next()? { 'Z' | 'Q' => vec![Do::Run("close")], _ => return Err(Stop::No) },
            'g' if matches!(r.peek()?, 'j' | 'k') => vec![Do::Rows(if r.next()? == 'j' { n as i32 } else { -(n as i32) }, false)],
            _ => {
                r.i -= 1;
                let go = self.movement(&v, &mut r, from, count, false)?;
                let to = v.flat((go.to.0, go.to.1.min(v.len(go.to.0).saturating_sub(1))));
                if to == at { vec![here] } else { vec![Do::Select(to, to)] }
            }
        })
    }

    fn on_selected(&mut self, v: &View, mut r: Read, count: Option<usize>) -> Result<Vec<Do>, Stop> {
        let (doc, c, n) = (v.doc, r.next()?, count.unwrap_or(1));
        let (a, z) = (self.ends.0.min(self.ends.1), self.ends.0.max(self.ends.1));
        let lines = self.mode == Mode::Lines;
        let (from, to) = (doc.place(a), doc.place((z + 1).min(v.flat(v.end()))));
        let last = doc.place(z);
        let op = match c { 'd' | 'x' | 'X' | 'D' => 'd', 'c' | 's' | 'S' | 'C' | 'R' => 'c', 'y' | 'Y' => 'y', '~' | 'u' | 'U' => c, _ => ' ' };
        if op != ' ' {
            self.mode = Mode::Normal;
            return Ok(self.operate(v, op, from, if lines { last } else { to }, lines, a, &[], None));
        }
        Ok(match c {
            'v' | 'V' => {
                let mode = if c == 'v' { Mode::Visual } else { Mode::Lines };
                if self.mode == mode { self.mode = Mode::Normal; return Ok(vec![Do::Select(self.ends.1, self.ends.1)]) }
                self.mode = mode;
                self.show(v)
            }
            'o' | 'O' => { self.ends = (self.ends.1, self.ends.0); self.show(v) }
            'J' => { self.mode = Mode::Normal; joins(v, from.0, (last.0 - from.0).max(1)) }
            'r' => { let new = r.next()?; self.mode = Mode::Normal; let mut does = each_line(v, from, if lines { (last.0, v.len(last.0)) } else { to }, lines, |t| new.to_string().repeat(chars(t))); does.push(Do::Select(a, a)); does }
            'p' | 'P' => { let shown = self.shown; self.mode = Mode::Normal; vec![Do::Edit(shown.0.min(shown.1), shown.0.abs_diff(shown.1), String::new()), Do::Paste(false, n)] }
            'i' | 'a' => {
                let what = r.next()?;
                let (a, z, whole) = v.object(doc.place(self.ends.1), what, c == 'a', n).ok_or(Stop::No)?;
                if whole { self.mode = Mode::Lines; self.ends = (v.flat(a), v.flat(z)) } else if z > a { self.ends = (v.flat(a), v.flat(z) - 1) }
                self.show(v)
            }
            ':' => vec![Do::Run("palette")],
            '/' | '?' => vec![Do::Run("find")],
            'z' => match r.next()? { 'z' | '.' => vec![Do::Middle], _ => return Err(Stop::No) },
            'g' if matches!(r.peek()?, 'u' | 'U' | '~') => { let op = r.next()?; self.mode = Mode::Normal; self.operate(v, op, from, if lines { last } else { to }, lines, a, &[], None) }
            'g' if matches!(r.peek()?, 'j' | 'k') => vec![Do::Rows(if r.next()? == 'j' { n as i32 } else { -(n as i32) }, true)],
            _ => {
                r.i -= 1;
                let go = self.movement(v, &mut r, doc.place(self.ends.1), count, false)?;
                self.ends.1 = v.flat((go.to.0, go.to.1.min(v.len(go.to.0).saturating_sub(1))));
                self.show(v)
            }
        })
    }

    /// Delete, change, copy, or change the case of what is between two places; of whole turns, from one to the other.
    #[allow(clippy::too_many_arguments)]
    fn operate(&mut self, v: &View, op: char, a: Place, z: Place, lines: bool, at: usize, keys: &[char], again: Option<&str>) -> Vec<Do> {
        let (a, z) = if lines { ((a.0, 0), (z.0, v.len(z.0))) } else { (a, z) };
        let (from, to) = (v.flat(a), v.flat(z));
        self.want = None;
        match op {
            'y' => vec![self.keep(v.doc.slice(from, to), lines), if lines { Do::Select(at, at) } else { Do::Select(from, from) }],
            'd' => {
                if from == to && !lines { return vec![] }
                let copy = self.keep(v.doc.slice(from, to), lines);
                if !lines { return vec![copy, Do::Edit(from, to - from, String::new())] }
                if z.0 + 1 < v.lines() { return vec![copy, Do::Edit(from, to + 1 - from, String::new()), Do::Select(from, from)] }
                if a.0 == 0 { return vec![copy, Do::Edit(from, to - from, String::new())] }
                let above = v.flat((a.0 - 1, 0));
                vec![copy, Do::Edit(from - 1, to + 1 - from, String::new()), Do::Select(above, above)]
            }
            'c' => {
                let mut does = vec![];
                if from < to { does.push(self.keep(v.doc.slice(from, to), lines)); does.push(Do::Edit(from, to - from, String::new())) }
                // The old text's time goes to what is typed in its place, so it is one replacement when it is known.
                if let Some(text) = again.filter(|t| !t.is_empty() && from < to) {
                    let end = from + chars(text) - 1;
                    return vec![does.swap_remove(0), Do::Edit(from, to - from, text.into()), Do::Select(end, end)];
                }
                self.insert(v.doc, does, from, 1, keys, again)
            }
            _ => { let mut does = each_line(v, a, z, lines, |t| cased(op, t)); does.push(Do::Select(from, from)); does }
        }
    }

    fn movement(&mut self, v: &View, r: &mut Read, from: Place, count: Option<usize>, op: bool) -> Result<Went, Stop> {
        let (n, (l, c)) = (count.unwrap_or(1), from);
        let key = r.next()?;
        let want = self.want.take();
        let many = |f: &dyn Fn(Place) -> Place| { let mut p = from; for _ in 0..n { let q = f(p); if q == p { break } p = q } p };
        let upto = |to: Place| Ok(Went { to, kind: Kind::Upto });
        let with = |to: Place| Ok(Went { to, kind: Kind::With });
        let mut row = |to: Option<usize>| {
            let to = to.filter(|t| *t < v.lines()).ok_or(Stop::No)?;
            let want = want.unwrap_or(c);
            self.want = Some(want);
            Ok(Went { to: (to, want.min(v.len(to))), kind: Kind::Lines })
        };
        match key {
            'h' => upto((l, c.saturating_sub(n))),
            'l' | ' ' => upto((l, (c + n).min(v.len(l)))),
            'j' => row(Some((l + n).min(v.lines() - 1)).filter(|t| *t > l)),
            'k' => row(Some(l.saturating_sub(n)).filter(|t| *t < l)),
            '+' | '-' => { let to = if key == '+' { l + n } else { l.checked_sub(n).ok_or(Stop::No)? }; if to >= v.lines() { return Err(Stop::No) } Ok(Went { to: v.first_letter(to), kind: Kind::Lines }) }
            '_' => Ok(Went { to: v.first_letter((l + n - 1).min(v.lines() - 1)), kind: Kind::Lines }),
            'w' | 'W' => {
                let to = many(&|p| v.next_word(p, key == 'W'));
                // The last word of a turn, and not the line break too.
                upto(if op && to.0 > l && to.1 <= v.first_letter(to.0).1 { let mut p = to; while p.0 > l && p.1 <= v.first_letter(p.0).1 { p = (p.0 - 1, v.len(p.0 - 1)) } p } else { to })
            }
            'b' | 'B' => upto(many(&|p| v.word_start(p, key == 'B'))),
            'e' | 'E' => with(many(&|p| v.word_end(p, key == 'E'))),
            '0' => upto((l, 0)),
            '^' => upto(v.first_letter(l)),
            '$' => { let to = (l + n - 1).min(v.lines() - 1); self.want = Some(usize::MAX); upto((to, v.len(to))) }
            'G' => Ok(Went { to: v.first_letter(count.map_or(v.lines(), |n| n.min(v.lines())) - 1), kind: Kind::Lines }),
            'g' => match r.next()? {
                'g' => Ok(Went { to: v.first_letter(n.min(v.lines()) - 1), kind: Kind::Lines }),
                'e' | 'E' => with(many(&|p| v.last_word_end(p, r.keys[r.i - 1] == 'E'))),
                _ => Err(Stop::No),
            },
            '}' => upto(if l + n < v.lines() { (l + n, 0) } else { v.end() }),
            '{' => upto((if c > 0 { (l + 1).saturating_sub(n) } else { l.saturating_sub(n) }, 0)),
            ')' => upto(many(&|p| v.next_sentence(p))),
            '(' => upto(many(&|p| v.sentence_start(p))),
            'f' | 'F' | 't' | 'T' | ';' | ',' => {
                let (how, what) = match key {
                    ';' => self.sought.ok_or(Stop::No)?,
                    ',' => { let (how, what) = self.sought.ok_or(Stop::No)?; (if how.is_lowercase() { how.to_ascii_uppercase() } else { how.to_ascii_lowercase() }, what) }
                    _ => { let what = r.next()?; self.sought = Some((key, what)); (key, what) }
                };
                let line = v.line(l);
                // Going on with `t` does not stop where it stands already.
                let skip = usize::from(matches!(key, ';' | ',') && matches!(how, 't' | 'T') && n == 1);
                let is = |i: &usize| line[*i] == what;
                match how {
                    'f' | 't' => { let to = (c + 1 + skip..line.len()).filter(is).nth(n - 1).ok_or(Stop::No)?; with((l, if how == 'f' { to } else { to - 1 })) }
                    _ => { let to = (0..c.saturating_sub(skip)).rev().filter(is).nth(n - 1).ok_or(Stop::No)?; upto((l, if how == 'F' { to } else { to + 1 })) }
                }
            }
            _ => Err(Stop::No),
        }
    }

    /// What to do with what is on the clipboard; None: with what was kept last here.
    pub fn paste(&mut self, doc: &Doc, clipboard: Option<&str>, after: bool, times: usize, selected: (usize, usize)) -> Vec<Do> {
        let (text, lines) = match clipboard { Some(t) if t != self.kept.0 => (t.to_string(), t.ends_with('\n') && self.keys == Keys::Vim), _ => self.kept.clone() };
        if text.is_empty() { return vec![] }
        let at = selected.1;
        if self.keys != Keys::Vim {
            let (from, to) = (at.min(selected.0), at.max(selected.0));
            if self.keys == Keys::Emacs { if self.ring.last() != Some(&text) { self.ring.push(text.clone()) } self.yanked = Some((from, chars(&text), self.ring.len() - 1)) }
            return vec![Do::Edit(from, to - from, text)];
        }
        let v = View::new(doc);
        let (l, c) = doc.place(at);
        if lines {
            let all = vec![text.trim_end_matches('\n'); times.min(1000)].join("\n");
            let (at, new, to) = if after { let (end, spaces) = (v.flat((l, v.len(l))), v.line(l).iter().rev().take_while(|c| c.is_whitespace()).count()); (end, format!("\n{all}"), end - spaces + 1) } else { let start = v.flat((l, 0)); (start, format!("{all}\n"), start) };
            return vec![Do::Edit(at, 0, new), Do::Select(to, to)];
        }
        let at = if after && c < v.len(l) { at + 1 } else { at };
        let all = text.repeat(times.min(1000));
        let end = at + chars(&all) - 1;
        vec![Do::Edit(at, 0, all), Do::Select(end, end)]
    }

    /// One of [`COMMANDS`].  `selected`: from, and where the cursor is.
    pub fn run(&mut self, doc: &Doc, id: &str, selected: (usize, usize)) -> Vec<Do> {
        let v = View::new(doc);
        let at = selected.1;
        let (from, to) = (at.min(selected.0), at.max(selected.0));
        let (p, picked) = (doc.place(at), from < to);
        let (killed, yanked) = (std::mem::take(&mut self.killed), self.yanked.take());
        let marked = self.mark.is_some();
        let word = |mut p: Place| { while v.class(p, false) != Class::Word { match v.on(p) { Some(q) => p = q, None => return p } } while v.class(p, false) == Class::Word { match v.on(p) { Some(q) => p = q, None => return p } } p };
        let word_back = |mut p: Place| { while let Some(q) = v.back(p) { if v.class(q, false) == Class::Word { break } p = q } while let Some(q) = v.back(p).filter(|q| v.class(*q, false) == Class::Word) { p = q } p };
        let go = |to: Place| { let to = v.flat(to); vec![Do::Select(self.mark.unwrap_or(to), to)] };
        match id {
            "letter-back" => return go(v.back(p).unwrap_or(p)),
            "letter-on" => return go(v.on(p).unwrap_or(p)),
            "word-back" => return go(word_back(p)),
            "word-on" => return go(word(p)),
            "sentence-back" => return go(v.sentence_start(p)),
            "sentence-on" => return go(v.next_sentence(p)),
            "turn-start" => return go((p.0, 0)),
            "turn-end" => return go((p.0, v.len(p.0))),
            "text-start" => return go((0, 0)),
            "text-end" => return go(v.end()),
            "row-up" => return vec![Do::Rows(-1, marked)],
            "row-down" => return vec![Do::Rows(1, marked)],
            "page-up" => return vec![Do::Halves(-2, marked)],
            "page-down" => return vec![Do::Halves(2, marked)],
            "middle" => return vec![Do::Middle],
            "mark" => { self.mark = Some(at); return vec![Do::Select(at, at)] }
            "swap-mark" => { let Some(m) = self.mark.replace(at) else { return vec![] }; return vec![Do::Select(at, m)] }
            "cancel" => { self.mark = None; return vec![Do::Select(at, at)] }
            "select-all" => { let end = v.flat(v.end()); return vec![Do::Select(0, end)] }
            "select-turn" => {
                // Once more takes the next one too.
                let (first, last) = (doc.place(from).0, doc.place(to).0);
                let end = if last + 1 < v.lines() { v.flat((last + 1, 0)) } else { v.flat(v.end()) };
                return vec![Do::Select(v.flat((first, 0)), end)];
            }
            "paste" => return vec![Do::Paste(false, 1)],
            "paste-older" => {
                let Some((at, long, i)) = yanked else { return vec![] };
                let i = i.checked_sub(1).unwrap_or(self.ring.len() - 1);
                self.kept = (self.ring[i].clone(), false);
                let text = self.ring[i].clone();
                self.yanked = Some((at, chars(&text), i));
                return vec![Do::Edit(at, long, text)];
            }
            _ => {}
        }
        let gone = |a: usize, z: usize| if a < z { vec![Do::Edit(a, z - a, String::new())] } else { vec![] };
        let next = v.flat(word(p));
        match id {
            "delete-back" | "delete-on" | "delete-word-back" | "delete-word-on" | "delete-rest" | "delete-turn" | "cut" if picked && !matches!(id, "delete-rest" | "delete-turn") => {
                if id == "cut" { let copy = self.kill(doc.slice(from, to), None); [vec![copy], gone(from, to)].concat() } else { gone(from, to) }
            }
            "copy" if picked => { let copy = self.kill(doc.slice(from, to), None); self.mark = None; if self.keys == Keys::Emacs { vec![copy, Do::Select(at, at)] } else { vec![copy] } }
            "delete-back" => gone(at.saturating_sub(1), at),
            "delete-on" => gone(at, v.on(p).map_or(at, |_| at + 1)),
            "delete-word-back" | "delete-word-on" | "delete-rest" => {
                let (a, z) = match id { "delete-word-back" => (v.flat(word_back(p)), at), "delete-word-on" => (at, next), _ => { let end = v.flat((p.0, v.len(p.0))); (at, if end == at { v.on(p).map_or(at, |_| at + 1) } else { end }) } };
                if a == z { return vec![] }
                // What is killed in a row is yanked as one.
                let copy = self.kill(doc.slice(a, z), killed.then_some(id == "delete-word-back"));
                self.killed = true;
                [vec![copy], gone(a, z)].concat()
            }
            "delete-turn" => {
                let (first, last) = (doc.place(from).0, doc.place(to).0);
                self.operate(&v, 'd', (first, 0), (last, 0), true, at, &[], None)
            }
            "upper" | "lower" | "capital" => {
                let (a, z) = if picked { (from, to) } else { (at, next) };
                let old = doc.slice(a, z);
                let mut fresh = true;
                let new: String = match id { "upper" => cased('U', &old), "lower" => cased('u', &old),
                    _ => old.chars().map(|c| { let up = std::mem::replace(&mut fresh, !c.is_alphanumeric()); if up { c.to_uppercase().to_string() } else { c.to_lowercase().to_string() } }).collect() };
                if new.contains('\n') || old.is_empty() { return vec![] }
                vec![Do::Edit(a, z - a, new)]
            }
            "swap-letters" => {
                let c = if p.1 == v.len(p.0) { p.1.saturating_sub(1) } else { p.1 };
                let line = v.line(p.0);
                if c == 0 || line.len() < 2 { return vec![] }
                vec![Do::Edit(v.flat((p.0, c - 1)), 2, [line[c], line[c - 1]].iter().collect())]
            }
            _ => vec![],
        }
    }

    /// Keep what is taken out; `more`: with what was taken just before, in front of it or after it.
    fn kill(&mut self, text: String, more: Option<bool>) -> Do {
        match (more, self.ring.last_mut()) {
            (Some(true), Some(last)) => *last = text + last,
            (Some(false), Some(last)) => last.push_str(&text),
            _ => { self.ring.push(text); if self.ring.len() > 60 { self.ring.remove(0); } }
        }
        self.kept = (self.ring.last().cloned().unwrap_or_default(), false);
        Do::Copy(self.kept.0.clone())
    }
}

fn length(doc: &Doc) -> usize { doc.turns.iter().map(|t| t.len() + 1).sum::<usize>().saturating_sub(1) }

/// Make the next `n` turns one with this one, and leave the cursor where the last of them began.
fn joins(v: &View, l: usize, n: usize) -> Vec<Do> {
    let n = n.min(v.lines() - 1 - l);
    // From the last, so that the places of the others stand.
    (0..n).rev().map(|i| Do::Edit(v.flat((l + i, v.len(l + i))), 1, String::new())).collect()
}

/// Change what is between two places turn by turn, from the last: no turn becomes part of another.
fn each_line(v: &View, a: Place, z: Place, lines: bool, new: impl Fn(&str) -> String) -> Vec<Do> {
    (a.0..=z.0).rev().filter_map(|l| {
        let from = v.flat((l, if l == a.0 && !lines { a.1 } else { 0 }));
        let to = v.flat((l, if l == z.0 && !lines { z.1 } else { v.len(l) }));
        let old = v.doc.slice(from, to);
        let new = new(&old);
        (new != old).then(|| Do::Edit(from, to - from, new))
    }).collect()
}

/// Where one has been in the text.
#[derive(Debug, Default)]
pub struct Places { back: Vec<usize>, on: Vec<usize> }
impl Places {
    /// The cursor went from one place to another.  It is a jump when that is more than a turn away.
    pub fn went(&mut self, doc: &Doc, from: usize, to: usize) {
        if doc.place(from).0.abs_diff(doc.place(to).0) < 2 { return }
        if self.back.last() != Some(&from) { self.back.push(from) }
        if self.back.len() > 200 { self.back.remove(0); }
        self.on.clear();
    }
    pub fn back(&mut self, now: usize) -> Option<usize> { Places::step(&mut self.back, &mut self.on, now) }
    pub fn on(&mut self, now: usize) -> Option<usize> { Places::step(&mut self.on, &mut self.back, now) }
    fn step(from: &mut Vec<usize>, to: &mut Vec<usize>, now: usize) -> Option<usize> {
        while let Some(p) = from.pop() { if p != now { to.push(now); return Some(p) } }
        None
    }
    fn changed(&mut self, c: &Change) {
        let new = chars(&c.inserted);
        for p in self.back.iter_mut().chain(&mut self.on) { if *p >= c.at + c.removed { *p = *p - c.removed + new } else if *p > c.at { *p = c.at } }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Turn;

    /// An editor without a screen.  `|` in a text is the cursor.
    struct Editor { doc: Doc, hands: Hands, at: (usize, usize), ran: Vec<&'static str>, clipboard: Option<String> }
    impl Editor {
        fn new(keys: Keys, text: &str) -> Editor {
            let at = text.chars().position(|c| c == '|').unwrap_or(0);
            let turns = text.replace('|', "").split('\n').enumerate().map(|(i, l)| {
                let words: Vec<_> = l.split_whitespace().enumerate().map(|(w, x)| (x.to_string(), (i * 100 + w) as f64, (i * 100 + w + 1) as f64, 1.0)).collect();
                Turn { start: (i * 100) as f64, end: (i * 100 + 50) as f64, ..Turn::heard(Some(i), "", &words) }
            }).collect();
            Editor { doc: Doc::new((0..9).map(|i| crate::Speaker { name: format!("P{i}"), ..Default::default() }).collect(), turns), hands: Hands::new(keys), at: (at, at), ran: vec![], clipboard: None }
        }
        fn edit(&mut self, at: usize, gone: usize, new: &str) {
            let c = self.doc.edit(at, gone, new);
            self.hands.changed(&c);
            self.at = (c.cursor, c.cursor);
        }
        fn does(&mut self, all: Vec<Do>, since: Option<usize>) {
            let steps = since.unwrap_or(self.doc.steps());
            for d in all {
                match d {
                    Do::Select(a, z) => { let end = length(&self.doc); self.at = (a.min(end), z.min(end)) }
                    Do::Edit(at, gone, new) => { assert!(at + gone <= length(&self.doc), "outside the text: {at} {gone} {new:?}"); self.edit(at, gone, &new) }
                    Do::Paste(after, n) => { let c = self.clipboard.clone(); let more = self.hands.paste(&self.doc, c.as_deref(), after, n, self.at); self.does(more, Some(steps)) }
                    Do::Run(id @ ("undo" | "redo")) => if let Some(c) = if id == "undo" { self.doc.undo() } else { self.doc.redo() } { let at = self.hands.undone(&c); self.at = (at, at) },
                    Do::Run(id) => self.ran.push(id),
                    _ => {}
                }
            }
            if self.doc.steps() > steps { self.doc.one_step_since(steps) }
            if let Some(at) = self.hands.rest(&self.doc, self.at) { self.at = (at, at) }
        }
        /// Vim's way of writing keys: `<esc>`, `<c-r>`.
        fn keys(&mut self, keys: &str) -> &mut Self {
            let mut rest = keys;
            while let Some(c) = rest.chars().next() {
                let (key, typed) = if let Some((name, after)) = rest.strip_prefix('<').and_then(|r| r.split_once('>')).filter(|n| n.0.len() > 1) {
                    rest = after;
                    match name.strip_prefix("c-") { Some(l) => (Key { ctrl: true, name: l.into(), ..Key::default() }, None), None => (Key { name: match name { "esc" => "escape", n => n }.into(), ..Key::default() }, None) }
                } else { rest = &rest[c.len_utf8()..]; (Key { name: c.to_lowercase().to_string(), shift: c.is_uppercase(), ..Key::default() }, Some(c)) };
                let since = self.hands.steps_before();
                match self.hands.press(&self.doc, &key, typed, self.at) {
                    Some(all) => { let since = since.filter(|_| self.hands.block()); self.does(all, since) }
                    None => if let Some(c) = typed { let (a, z) = (self.at.0.min(self.at.1), self.at.0.max(self.at.1)); self.edit(a, z - a, &c.to_string()) },
                }
            }
            self
        }
        fn run(&mut self, ids: &str) -> &mut Self { for id in ids.split(' ') { assert!(COMMANDS.contains(&id), "{id}"); let all = self.hands.run(&self.doc, id, self.at); self.does(all, None) } self }
        fn is(&self) -> String { let t = self.doc.text(); let i = t.char_indices().nth(self.at.1).map_or(t.len(), |c| c.0); format!("{}|{}", &t[..i], &t[i..]) }
    }
    fn vim(text: &str, keys: &str) -> String { Editor::new(Keys::Vim, text).keys(keys).is() }

    #[test]
    fn vim_moves() {
        for (text, keys, now) in [
            ("|one two, three", "w", "one |two, three"), ("|one two, three", "2w", "one two|, three"), ("|one two, three", "2W", "one two, |three"),
            ("|one two", "e", "on|e two"), ("|one two", "ee", "one tw|o"), ("one t|wo", "b", "one |two"), ("one |two", "bb", "|one two"), ("one t|wo", "ge", "on|e two"),
            ("|one two", "$", "one tw|o"), ("one t|wo", "0", "|one two"), ("|one\ntwo", "w", "one\n|two"), ("one\n|two", "b", "|one\ntwo"),
            ("|one two", "ft", "one |two"), ("|one two", "to", "one t|wo"), ("|abcabc", "fc;", "abcab|c"), ("|abcabc", "fc;,", "ab|cabc"), ("|abcabcabc", "tc;", "abca|bcabc"),
            ("lo|ng line\nab\nlong line", "jj", "long line\nab\nlo|ng line"), ("|ab\nabcd", "$j", "ab\nabc|d"), ("|a\nb\nc", "G", "a\nb\n|c"), ("a\nb\n|c", "gg", "|a\nb\nc"), ("|a\nb\nc", "2G", "a\n|b\nc"),
            ("|One. Two? Three", "))", "One. Two? |Three"), ("One. Two? Th|ree", "((", "One. |Two? Three"), ("o|ne", "hhh", "|one"), ("|one", "9l", "on|e"), ("|", "wbe$jkx", "|"),
        ] { assert_eq!(vim(text, keys), now, "{text:?} {keys}") }
    }

    #[test]
    fn vim_edits() {
        for (text, keys, now) in [
            ("|one two three", "dw", "|two three"), ("|one two three", "2dw", "|three"), ("|one two three", "d2w", "|three"), ("one |two\nthree", "dw", "one| \nthree"), ("one |two", "db", "|two"),
            ("|one two", "de", "| two"), ("one |two three", "D", "one| "), ("|one two", "x", "|ne two"), ("|one two", "3x", "| two"), ("on|e", "x", "o|n"), ("on|e", "X", "o|e"),
            ("|one two", "cwfour<esc>", "fou|r two"), ("|a b", "cwx<esc>", "|x b"), ("one t|wo three", "ciwx<esc>", "one |x three"), ("one t|wo three", "daw", "one |three"), ("one two th|ree", "daw", "one tw|o"),
            ("He said \"n|o way\" twice", "ci\"yes<esc>", "He said \"ye|s\" twice"), ("a (b |c) d", "di(", "a (|) d"), ("a (b |c) d", "da(", "a | d"), ("say «n|ei» til", "di«", "say «|» til"),
            ("One. T|wo now. Three.", "das", "One. |Three."), ("One. T|wo now. Three.", "cisX.<esc>", "One. X|. Three."),
            ("|one", "ix<esc>", "|xone"), ("|one", "ax<esc>", "o|xne"), ("o|ne", "Ax<esc>", "one|x"), ("o|ne", "Ix<esc>", "|xone"), ("|one", "3ix<esc>", "xx|xone"),
            ("|one two", "xp", "n|oe two"), ("|one two", "ywP", "one| one two"), ("|one", "~~", "ON|e"), ("|one two", "gUw", "|ONE two"), ("ONE |TWO", "guu", "|one two"), ("|one", "rx", "|xne"), ("|one", "2rx", "x|xe"), ("|one", "5rx", "|one"),
            ("|one two", "dfo", "|"), ("|one two", "dtw", "|wo"), ("|one two", "ctwx<esc>", "|xwo"), ("one\n|two", "cc<esc>", "one\n|"),
        ] { assert_eq!(vim(text, keys), now, "{text:?} {keys}") }
    }

    #[test]
    fn vim_has_turns_for_lines_and_each_keeps_its_speaker_and_times() {
        let mut e = Editor::new(Keys::Vim, "one\nt|wo\nthree");
        e.keys("dd");
        assert_eq!((e.is(), e.doc.turns[1].speaker, e.doc.turns[1].starts()), ("one\n|three".into(), Some(2), 200.0));
        assert_eq!(e.keys("dd").is(), "|one");
        assert_eq!((e.doc.turns[0].speaker, e.doc.turns[0].ends()), (Some(0), 1.0));
        assert_eq!(e.keys("u").is(), "one\n|three");
        assert_eq!((e.keys("u").is(), e.doc.turns[1].speaker), ("one\nt|wo\nthree".into(), Some(1)));
        // Put back where it was, it has its speaker and times again; elsewhere it has the times of where it is.
        for (keys, turn, speaker, start) in [("jddP", 1, Some(1), 100.0), ("jddkp", 1, Some(1), 100.0), ("ddP", 0, Some(0), 0.0), ("Gddp", 2, Some(2), 200.0), ("ddp", 1, Some(1), 101.0)] {
            let mut e = Editor::new(Keys::Vim, "|one\ntwo\nthree");
            let was = e.doc.text();
            e.keys(keys);
            let t = &e.doc.turns[turn];
            assert_eq!((t.speaker, t.starts(), e.doc.text() == was), (speaker, start, keys != "ddp"), "{keys}");
        }
        for (text, keys, now) in [
            ("|one\ntwo", "ddp", "two\n|one"), ("|one\ntwo", "yyp", "one\n|one\ntwo"), ("one\n|two", "yyP", "one\n|two\ntwo"), ("|one\ntwo\nthree", "2dd", "|three"), ("|one\ntwo\nthree", "dj", "|three"), ("one\ntwo\n|three", "dgg", "|"),
            ("|one\ntwo\nthree", "J", "one| two\nthree"), ("|one\ntwo\nthree", "3J", "one| two three"), ("|one", "otwo<esc>", "one\ntw|o"), ("|one", "Otwo<esc>", "tw|o\none"), ("|one\ntwo", "yypp", "one\none\n|one\ntwo"),
        ] { assert_eq!(vim(text, keys), now, "{text:?} {keys}") }
    }

    #[test]
    fn vim_selects() {
        for (text, keys, now) in [
            ("|one two", "vex", "| two"), ("on|e two", "vbd", "| two"), ("|one two three", "vwwd", "|hree"), ("|one\ntwo\nthree", "Vjd", "|three"), ("|one two", "veU", "|ONE two"), ("|one two", "viwcx<esc>", "|x two"),
            ("|one two", "ve<esc>x", "on| two"), ("|one\ntwo", "Vj~", "|ONE\nTWO"), ("on|e two", "vohd", "o| two"), ("|one\ntwo\nthree", "VjJ", "one| two\nthree"), ("|one two", "yewviwp", "one on|e"),
        ] { assert_eq!(vim(text, keys), now, "{text:?} {keys}") }
        // The speakers of the turns between are not lost when the case is changed over several.
        let mut e = Editor::new(Keys::Vim, "|one\ntwo\nthree");
        e.keys("VGU");
        assert_eq!((e.doc.text(), e.doc.turns[1].speaker), ("ONE\nTWO\nTHREE".into(), Some(1)));
        assert_eq!(e.keys("u").doc.text(), "one\ntwo\nthree");
        // What the pointer selected is selected in Vim too.
        let mut e = Editor::new(Keys::Vim, "one two");
        e.at = (0, 3);
        assert_eq!(e.keys("d").is(), "| two");
    }

    #[test]
    fn vim_does_it_again_and_undoes_what_was_typed_as_one() {
        for (text, keys, now) in [
            ("|one two three", "dw.", "|three"), ("|a b c", "cwxy<esc>w.", "xy x|y c"), ("|one\ntwo", "A!<esc>j.", "one!\ntwo|!"), ("|one two three four", "dw3.", "|"), ("|abc", "x..", "|"), ("|one", "ix y<esc>u", "|one"),
            ("|one two", "cwa b c<esc>u", "|one two"), ("|one two", "cwa b c<esc>u<c-r>", "|a b c two"), ("|one", "otwo three<esc>u", "on|e"), ("|one two", "dwu", "|one two"), ("|abcdef", "xxxuu", "|bcdef"),
        ] {
            assert_eq!(vim(text, keys), now, "{text:?} {keys}")
        }
    }

    #[test]
    fn vim_leaves_the_rest_to_the_app() {
        let mut e = Editor::new(Keys::Vim, "|one two one");
        e.keys(":/nN<c-o><c-i>");
        assert_eq!(e.ran, ["palette", "find", "find-next", "find-back", "place-back", "place-on"]);
        assert_eq!(e.hands.press(&e.doc, &Key { ctrl: true, name: "e".into(), ..Key::default() }, None, (0, 0)), None);
        assert_eq!(e.hands.press(&e.doc, &Key { name: "escape".into(), ..Key::default() }, None, (0, 0)), None);
        assert_eq!(e.hands.press(&e.doc, &Key { name: "*".into(), ..Key::default() }, Some('*'), (0, 0)), Some(vec![Do::Find("one".into(), true)]));
        // What is no command is not typed either, and a half one can be given up.
        assert_eq!(e.keys("Qdq").is(), "|one two one");
        e.keys("d");
        assert!(e.hands.waits());
        assert_eq!(e.keys("<esc>w").is(), "one |two one");
        // Copied elsewhere.
        e.clipboard = Some("else ".into());
        assert_eq!(e.keys("P").is(), "one else| two one");
    }

    #[test]
    fn emacs_moves_kills_and_yanks() {
        let emacs = |text: &str, ids: &str| Editor::new(Keys::Emacs, text).run(ids).is();
        for (text, ids, now) in [
            ("|one two", "word-on word-on word-back", "one |two"), ("|one two", "turn-end letter-back", "one tw|o"), ("|one two three", "delete-word-on delete-word-on paste", "one two| three"), ("one two three|", "delete-word-back delete-word-back paste", "one two three|"),
            ("|one two", "delete-rest paste paste", "one twoone two|"), ("|one two", "mark word-on cut turn-end paste", " twoone|"), ("|one two", "mark word-on copy turn-end paste", "one twoone|"),
            ("|one two", "delete-word-on letter-on delete-word-on paste paste-older", " one|"), ("|one two", "upper lower", "ONE two|"), ("|one", "capital", "One|"), ("ab|", "swap-letters", "ba|"), ("one|\ntwo", "delete-rest", "one| two"),
            ("one\nt|wo\nthree", "delete-turn", "one\n|three"), ("|", "delete-back delete-on delete-word-back delete-rest cut copy paste upper swap-letters select-turn delete-turn", "|"),
        ] { assert_eq!(emacs(text, ids), now, "{text:?} {ids}") }
        let mut e = Editor::new(Keys::Vscode, "one\nt|wo\nthree");
        assert_eq!((e.run("select-turn").at, e.run("select-turn").at), ((4, 8), (4, 13)));
    }

    #[test]
    fn back_and_forward_go_to_where_one_was_also_after_editing() {
        let mut e = Editor::new(Keys::Vscode, "a\nb\nc\nd\ne\nf");
        e.hands.places.went(&e.doc, 0, 6);
        e.hands.places.went(&e.doc, 6, 8);
        e.hands.places.went(&e.doc, 6, 10);
        e.edit(2, 0, "bbb ");
        assert_eq!([e.hands.places.back(14), e.hands.places.back(10), e.hands.places.on(0), e.hands.places.on(10), e.hands.places.on(14)], [Some(10), Some(0), Some(10), Some(14), None]);
    }

    /// Whatever is pressed: nothing outside the text is asked for, no undoing fails, and the text comes back.
    #[test]
    fn any_keys_in_any_order() {
        let mut seed = 7u64;
        let mut dice = move |n: usize| { seed ^= seed << 13; seed ^= seed >> 7; seed ^= seed << 17; (seed % n as u64) as usize };
        let some = ["h", "j", "k", "l", "w", "b", "e", "W", "B", "E", "0", "$", "^", "G", "gg", "ge", "(", ")", "{", "}", "f ", "t ", "Fo", ";", ",", "d", "c", "y", "gu", "g~", "iw", "aw", "is", "as", "ip", "i\"", "a(", "x", "X", "s", "D", "C", "S", "Y", "J", "p", "P", "r!", "~", ".",
            "u", "<c-r>", "i", "a", "o", "O", "A", "I", "v", "V", "<esc>", "<esc>", "<esc>", "2", "3", "æ", " ", "ord ", "<enter>", "<backspace>", "<delete>", "\""];
        for round in 0..400 {
            let start = ["", "one two (three) \"four five\". Six!\n\n seven\nåtte 🎉 ni", "a\nb\nc\nd"][round % 3];
            let mut e = Editor::new(Keys::Vim, start);
            let start = e.doc.text();
            for _ in 0..60 {
                e.keys(some[dice(some.len())]);
                assert!(e.at.0.max(e.at.1) <= length(&e.doc));
                if length(&e.doc) > 5000 { break }
            }
            e.keys("<esc><esc><esc>");
            let now = e.doc.text();
            let mut n = 0;
            while e.doc.undo().is_some() { n += 1 }
            assert_eq!(e.doc.text(), start);
            for _ in 0..n { e.doc.redo(); }
            assert_eq!(e.doc.text(), now);
        }
    }

    /// Undoing several steps as one says rightly what changed.
    #[test]
    fn a_change_of_many_steps_is_told_as_one() {
        let mut seed = 3u64;
        let mut dice = move |n: usize| { seed ^= seed << 13; seed ^= seed >> 7; seed ^= seed << 17; (seed % n.max(1) as u64) as usize };
        for _ in 0..300 {
            let mut e = Editor::new(Keys::Vscode, "one two\nthree\nfour five six");
            for _ in 0..3 {
                let steps = e.doc.steps();
                for _ in 0..dice(5) + 1 { let long = length(&e.doc); let at = dice(long + 1); let gone = dice((long - at).min(6) + 1); e.doc.edit(at, gone, ["", "x", "y z", "\n", "a\nb"][dice(5)]); }
                e.doc.one_step_since(steps);
            }
            let mut screen: Vec<char> = e.doc.text().chars().collect();
            for back in [true, true, true, false, false, false] {
                let Some(c) = (if back { e.doc.undo() } else { e.doc.redo() }) else { continue };
                screen.splice(c.at..c.at + c.removed, c.inserted.chars());
                assert_eq!(screen.iter().collect::<String>(), e.doc.text());
            }
        }
    }
}
