//! Finding words in the transcript, and the words the model was unsure of.

use crate::Doc;

/// Every place `what` stands: its first character and its length.  Small and capital
/// letters are the same unless `exact`; with `whole`, only whole words count.
pub fn find(doc: &Doc, what: &str, exact: bool, whole: bool) -> Vec<(usize, usize)> {
    let fold = |c: char| if exact { c } else { let mut l = c.to_lowercase(); match (l.next(), l.next()) { (Some(a), None) => a, _ => c } };
    let needle: Vec<char> = what.chars().map(fold).collect();
    if needle.is_empty() { return Vec::new() }
    let (mut found, mut start) = (Vec::new(), 0);
    for turn in &doc.turns {
        let text: Vec<char> = turn.text.chars().map(fold).collect();
        let letter = |i: Option<usize>| i.and_then(|i| text.get(i)).is_some_and(|c| c.is_alphanumeric());
        let mut i = 0;
        while i + needle.len() <= text.len() {
            if text[i..].starts_with(&needle) && !(whole && (letter(i.checked_sub(1)) || letter(Some(i + needle.len())))) {
                found.push((start + i, needle.len()));
                i += needle.len();
            } else { i += 1 }
        }
        start += text.len() + 1;
    }
    found
}

/// Below this the model was unsure of a word.
pub const DOUBT: f32 = 0.5;

/// The words the model was less sure of than `limit`: first character and length.
pub fn doubtful(doc: &Doc, limit: f32) -> Vec<(usize, usize)> {
    let (mut found, mut start) = (Vec::new(), 0);
    for turn in &doc.turns {
        found.extend(turn.words.iter().filter(|w| (0.0..limit).contains(&w.sure)).map(|w| (start + w.at, w.len)));
        start += turn.len() + 1;
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Turn;

    fn doc() -> Doc {
        let line = |text: &str, sure| Turn::heard(None, "", &text.split(' ').map(|w| (w.to_string(), 0.0, 0.0, sure)).collect::<Vec<_>>());
        Doc::new(vec![], vec![line("Åse sa at åsen er høy", 0.9), line("NAV og navn", 0.2)])
    }

    #[test]
    fn letters_of_either_size_are_found_and_whole_words_on_request() {
        assert_eq!(find(&doc(), "åse", false, false), [(0, 3), (10, 3)]);
        assert_eq!(find(&doc(), "åse", false, true), [(0, 3)]);
        assert_eq!(find(&doc(), "nav", false, true), [(22, 3)]);
        assert_eq!(find(&doc(), "nav", true, false), [(29, 3)]);
        assert!(find(&doc(), "", false, false).is_empty());
    }

    #[test]
    fn words_the_model_doubted_are_found_until_somebody_corrects_them() {
        let mut d = doc();
        assert_eq!(doubtful(&d, 0.5).len(), 3);
        d.edit(22, 3, "Nav");
        assert_eq!(doubtful(&d, 0.5), [(26, 2), (29, 4)]);
    }
}
