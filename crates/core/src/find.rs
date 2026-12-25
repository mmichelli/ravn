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

/// The places of any of several words, in the order they stand in; where two overlap, the first.
pub fn any(doc: &Doc, what: &[String], whole: bool) -> Vec<(usize, usize)> {
    let mut all: Vec<_> = what.iter().flat_map(|w| find(doc, w, false, whole)).collect();
    all.sort_by_key(|p| (p.0, std::cmp::Reverse(p.1)));
    let mut end = 0;
    all.retain(|p| { let free = p.0 >= end; if free { end = p.0 + p.1 } free });
    all
}

/// Other ways the text spells a name: a model that does not know it hears it now as this, now as
/// that.  The most used first, with how many there are.
pub fn alike(doc: &Doc, what: &str) -> Vec<(String, usize)> {
    let what = what.trim().to_lowercase();
    let n = what.chars().count();
    if n < 4 || what.contains(char::is_whitespace) { return Vec::new() }
    let sounds = sound(&what);
    let mut all: std::collections::BTreeMap<String, (String, usize)> = std::collections::BTreeMap::new();
    for t in &doc.turns { for w in &t.words {
        let word = t.word(w).trim_matches(|c: char| !c.is_alphanumeric());
        // Only what is written as a name: "Kari" is not "bare".
        if !word.starts_with(char::is_uppercase) { continue }
        let low = word.to_lowercase();
        // "Karis" is found with "Kari" already.
        if low.starts_with(&what) || low.chars().count().abs_diff(n) > 2 { continue }
        let far = apart(&low, &what);
        if far <= 1 || (far <= 2 && n >= 6) || sound(&low) == sounds { all.entry(low).or_insert_with(|| (word.into(), 0)).1 += 1 }
    } }
    let mut all: Vec<_> = all.into_values().collect();
    all.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    all.truncate(6);
    all
}

/// How a word sounds, roughly: letters that are said alike are one, doubled ones and silent h's are gone.
fn sound(word: &str) -> String {
    let mut out = String::new();
    for c in word.chars() {
        let c = match c { 'c' | 'q' => 'k', 'z' => 's', 'w' => 'v', 'y' | 'j' => 'i', 'æ' | 'ä' => 'e', 'ö' => 'ø', 'd' => 't', 'h' => continue, c => c };
        if !out.ends_with(c) { out.push(c) }
    }
    out
}

/// How many letters must be changed, added or taken away to make one word the other.
fn apart(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.chars().enumerate() {
        let mut corner = row[0];
        row[0] = i + 1;
        for j in 0..b.len() { let up = row[j + 1]; row[j + 1] = (corner + usize::from(x != b[j])).min(up + 1).min(row[j] + 1); corner = up }
    }
    row[b.len()]
}

/// A time as it is written in a quote or a margin: "12:34", "1:02:03".  In seconds.
pub fn time(text: &str) -> Option<f64> {
    let parts: Vec<&str> = text.trim().trim_matches(['[', ']', '(', ')']).split(':').collect();
    if !(2..=3).contains(&parts.len()) || parts.iter().any(|p| p.is_empty() || p.len() > 3 || !p.bytes().all(|b| b.is_ascii_digit())) { return None }
    Some(parts.iter().fold(0.0, |all, p| all * 60.0 + p.parse::<f64>().unwrap_or(0.0)))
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

    #[test]
    fn a_name_spelled_in_several_ways_is_put_right_at_once() {
        let words: Vec<_> = "Jørn sa at Jørund og Jörn og Hjørn møtte Kristoffersen, Christoffersen og Kristofersen i Jørns barn".split(' ').enumerate().map(|(i, w)| (w.to_string(), i as f64, i as f64 + 0.9, 0.9)).collect();
        let mut d = Doc::new(vec![], vec![crate::Turn::heard(None, "", &words)]);
        let names = |d: &Doc, w: &str| alike(d, w).into_iter().map(|a| a.0).collect::<Vec<_>>();
        assert_eq!(names(&d, "Jørn"), ["Hjørn", "Jörn"]);
        assert_eq!(names(&d, "Kristoffersen"), ["Christoffersen", "Kristofersen"]);
        assert!(names(&d, "møtte").is_empty() && names(&d, "og").is_empty());
        let places = any(&d, &["Kristoffersen".into(), "Christoffersen".into(), "Kristofersen".into()], true);
        assert_eq!(places.len(), 3);
        d.replace_all(&places, "Kristoffersen", 0);
        assert_eq!(d.text().matches("Kristoffersen").count(), 3);
        d.undo();
        assert_eq!(d.text().matches("Kristoffersen").count(), 1, "one undo takes all of it back");
    }

    #[test]
    fn a_time_from_a_quote_is_found() {
        assert_eq!((time("12:34"), time(" (1:02:03) "), time("0:05")), (Some(754.0), Some(3723.0), Some(5.0)));
        for not in ["", "12", "a:b", "1:2:3:4", "12:", "-1:20", "kl 12:30"] { assert_eq!(time(not), None, "{not}") }
    }
}
