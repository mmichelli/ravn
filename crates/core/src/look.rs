//! How the text looks: styles on some of its letters, and the font of all of it.
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Style { Bold, Italic, Underline, Yellow, Green, Blue }
impl Style {
    pub const ALL: [Style; 6] = [Style::Bold, Style::Italic, Style::Underline, Style::Yellow, Style::Green, Style::Blue];
    /// Marked with a colour: a letter has one at most.
    pub fn is_mark(self) -> bool { matches!(self, Style::Yellow | Style::Green | Style::Blue) }
    pub fn id(self) -> &'static str { match self { Style::Bold => "bold", Style::Italic => "italic", Style::Underline => "underline", Style::Yellow => "yellow", Style::Green => "green", Style::Blue => "blue" } }
    /// The style an action gives.
    pub fn of(action: &str) -> Option<Style> { let id = action.strip_prefix("mark-").unwrap_or(action); Style::ALL.into_iter().find(|s| s.id() == id) }
}

/// Some letters of a turn, by the first and their number, and how they look.  Those of one style never touch.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(from = "(usize, usize, Style)", into = "(usize, usize, Style)")]
pub struct Look { pub at: usize, pub len: usize, pub style: Style }
impl From<(usize, usize, Style)> for Look { fn from((at, len, style): (usize, usize, Style)) -> Look { Look { at, len, style } } }
impl From<Look> for (usize, usize, Style) { fn from(l: Look) -> Self { (l.at, l.len, l.style) } }

/// Put in order, joined where they touch, and nothing beyond the end of the text.
pub(crate) fn tidy(looks: &mut Vec<Look>, len: usize) {
    looks.sort_by_key(|l| (l.style as u8, l.at));
    let mut out: Vec<Look> = Vec::new();
    for l in looks.drain(..) {
        let end = (l.at + l.len).min(len);
        if l.at >= end { continue }
        match out.last_mut() {
            Some(o) if o.style == l.style && o.at + o.len >= l.at => o.len = (o.at + o.len).max(end) - o.at,
            _ => out.push(Look { len: end - l.at, ..l }),
        }
    }
    *looks = out;
}

/// Whether all of `from..to` has a style.
pub(crate) fn has(looks: &[Look], from: usize, to: usize, style: Style) -> bool { looks.iter().any(|l| l.style == style && l.at <= from && l.at + l.len >= to) }

/// Take a style from some letters.
pub(crate) fn take(looks: &mut Vec<Look>, from: usize, to: usize, style: Style) {
    for l in std::mem::take(looks) {
        let end = l.at + l.len;
        if l.style != style || end <= from || l.at >= to { looks.push(l); continue }
        if l.at < from { looks.push(Look { len: from - l.at, ..l }) }
        if end > to { looks.push(Look { at: to, len: end - to, ..l }) }
    }
}
pub(crate) fn give(looks: &mut Vec<Look>, from: usize, to: usize, style: Style) {
    if style.is_mark() { for s in Style::ALL.into_iter().filter(|s| s.is_mark()) { take(looks, from, to, s) } }
    looks.push(Look { at: from, len: to - from, style });
}

/// `removed` letters at `at` have become `new`.
pub(crate) fn edited(looks: &mut Vec<Look>, at: usize, removed: usize, new: &str) {
    if looks.is_empty() { return }
    let (added, gone) = (new.chars().count(), at + removed);
    for l in looks.iter_mut() {
        let (from, to) = (l.at, l.at + l.len);
        // What takes the place of styled letters looks as they did; so does what is written on to a styled word.
        let covers = removed > 0 && from <= at && to >= gone;
        let writes_on = removed == 0 && to == at && !new.starts_with(char::is_whitespace);
        let from = if from <= at && (covers || from < at || removed > 0) { from.min(at) } else if from >= gone { from - removed + added } else { at + added };
        let to = if covers || writes_on || to >= gone && to > at { to - removed + added } else { to.min(at) };
        (l.at, l.len) = (from, to.saturating_sub(from));
    }
    looks.retain(|l| l.len > 0);
}

/// The font of the transcript.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Font { #[default] Plain, Serif, Typewriter }

/// How the whole transcript is set.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Dress { pub font: Font,
    /// The height of the letters on the screen, in pixels at the computer's usual size of text.
    pub size: u32,
    /// How far apart the lines are, in hundredths of the size.
    pub apart: u32 }
impl Dress {
    pub const SIZES: (u32, u32) = (12, 32);
    pub const APART: [u32; 3] = [125, 145, 175];
    pub fn sized(self, size: u32) -> Dress { Dress { size: size.clamp(Dress::SIZES.0, Dress::SIZES.1), ..self } }
}
impl Default for Dress { fn default() -> Dress { Dress { font: Font::Plain, size: 17, apart: 145 } } }
