//! Finding when each word of a text was said, from what the engine hears in the recording.

use crate::Doc;
use std::collections::HashMap;

/// As much of the text as this must be found in the sound, or the two do not belong together.
const ENOUGH: f64 = 0.25;
/// How long a letter takes to say, about, in seconds.
const LETTER: f64 = 0.07;
/// The longest stretches between two sure places that are compared word by word: their lengths multiplied.
const COMPARED: usize = 4_000_000;

/// Which of `a` are which of `b`, in order.
fn pairs(a: &[u32], b: &[u32]) -> Vec<(usize, usize)> {
    // Three words in a row that come once in each are the same place.
    let once = |w: &[u32]| { let mut m: HashMap<[u32; 3], Option<usize>> = HashMap::new(); for (i, x) in w.windows(3).enumerate() { m.entry([x[0], x[1], x[2]]).and_modify(|n| *n = None).or_insert(Some(i)); } m };
    let there = once(b);
    let mut sure: Vec<(usize, usize)> = once(a).into_iter().filter_map(|(k, i)| Some((i?, (*there.get(&k)?)?))).collect();
    sure.sort_unstable();
    // The longest row of them that goes forward in both.
    let (mut ends, mut before): (Vec<usize>, Vec<Option<usize>>) = (Vec::new(), vec![None; sure.len()]);
    for i in 0..sure.len() {
        let at = ends.partition_point(|&e| sure[e].1 < sure[i].1);
        before[i] = at.checked_sub(1).map(|p| ends[p]);
        if at == ends.len() { ends.push(i) } else { ends[at] = i }
    }
    let (mut row, mut next) = (Vec::new(), ends.last().copied());
    while let Some(i) = next { row.push(sure[i]); next = before[i] }
    row.reverse();
    row.push((a.len(), b.len()));
    let (mut out, mut from) = (Vec::new(), (0, 0));
    for (i, j) in row {
        if i < from.0 || j < from.1 { continue }
        between(&a[from.0..i], &b[from.1..j], from, &mut out);
        if i < a.len() { out.push((i, j)) }
        from = (i + 1, j + 1);
    }
    out
}

/// The most words two short stretches have in common, in order.
fn between(a: &[u32], b: &[u32], from: (usize, usize), out: &mut Vec<(usize, usize)>) {
    if a.is_empty() || b.is_empty() || a.len() * b.len() > COMPARED { return }
    let wide = b.len() + 1;
    let mut most = vec![0_u16; (a.len() + 1) * wide];
    for i in (0..a.len()).rev() { for j in (0..b.len()).rev() {
        most[i * wide + j] = if a[i] == b[j] { most[(i + 1) * wide + j + 1] + 1 } else { most[(i + 1) * wide + j].max(most[i * wide + j + 1]) };
    } }
    let (mut i, mut j) = (0, 0);
    while i < a.len() && j < b.len() {
        if a[i] == b[j] { out.push((from.0 + i, from.1 + j)); i += 1; j += 1 }
        else if most[(i + 1) * wide + j] >= most[i * wide + j + 1] { i += 1 } else { j += 1 }
    }
}

impl Doc {
    /// Give each word the time it was said, from the words heard with their times.  No letter is
    /// changed.  False, and nothing done, when too little of the text is heard in the recording.
    pub fn fit(&mut self, heard: &[(String, f64, f64)]) -> bool {
        let mut known: HashMap<String, u32> = HashMap::new();
        let mut number = |w: &str| { let w: String = w.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect(); let n = known.len() as u32; *known.entry(w).or_insert(n) };
        let written: Vec<(u32, usize)> = self.turns.iter().flat_map(|t| t.words.iter().map(|w| (t.word(w).to_string(), w.len))).map(|(w, n)| (number(&w), n)).collect();
        let said: Vec<u32> = heard.iter().map(|w| number(&w.0)).collect();
        let found = pairs(&written.iter().map(|w| w.0).collect::<Vec<_>>(), &said);
        if written.is_empty() || (found.len() as f64) < written.len() as f64 * ENOUGH { return false }

        let mut times = vec![(0.0, 0.0); written.len()];
        let takes = |r: std::ops::Range<usize>| written[r].iter().map(|w| (w.1 + 1) as f64 * LETTER).sum::<f64>();
        let (mut next, mut end) = (0, 0.0_f64);
        for (i, start, stop) in found.iter().map(|&(i, j)| (i, heard[j].1, heard[j].2)).chain([(written.len(), f64::MAX, f64::MAX)]) {
            // Words that were not heard: at the pace of speech, and no further than to the next that was.
            let long = takes(next..i);
            let mut at = if next == 0 { (start - long).max(0.0) } else { end };
            if at == f64::MAX { at = end }
            let pace = if long > 0.0 { ((start - at).max(0.0) / long).min(1.0) } else { 1.0 };
            for k in next..i { let to = at + (written[k].1 + 1) as f64 * LETTER * pace; times[k] = (at, to); at = to }
            if i < written.len() { times[i] = (start.max(end), stop.max(start).max(end)); end = times[i].1 }
            next = i + 1;
        }
        let mut times = times.into_iter();
        for t in &mut self.turns {
            for (w, (a, z)) in t.words.iter_mut().zip(times.by_ref()) { (w.start, w.end) = (a, z) }
        }
        // Turns without words are where the one before them ends.
        let mut at = 0.0;
        for t in &mut self.turns { if t.words.is_empty() { (t.start, t.end) = (at, at) } else { (t.start, t.end) = (t.words[0].start, t.words[t.words.len() - 1].end) } at = t.end }
        self.forget();
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Turn;

    fn text(lines: &[&str]) -> Doc { Doc::new(vec![], lines.iter().map(|l| Turn::heard(None, "", &l.split(' ').map(|w| (w.to_string(), 0.0, 0.0, 1.0)).collect::<Vec<_>>())).collect()) }
    fn heard(said: &str) -> Vec<(String, f64, f64)> { said.split(' ').enumerate().map(|(i, w)| (w.to_string(), i as f64, i as f64 + 0.5)).collect() }

    #[test]
    fn words_get_the_time_they_were_said_and_keep_their_letters() {
        let mut d = text(&["Hei, og velkommen til Isaksen.", "Takk skal du ha!"]);
        assert!(d.fit(&heard("hei og velkommen til isak sen eh takk skal du ha")));
        assert_eq!(d.text(), "Hei, og velkommen til Isaksen.\nTakk skal du ha!");
        assert_eq!(d.turns[0].words.iter().map(|w| w.start).collect::<Vec<_>>(), [0.0, 1.0, 2.0, 3.0, 3.5]);
        assert_eq!((d.turns[1].starts(), d.turns[1].words[3].start), (7.0, 10.0));
        assert!(d.turns[0].ends() <= 7.0);
    }

    #[test]
    fn another_recording_changes_nothing() {
        let mut d = text(&["dette er en helt annen tekst om noe annet"]);
        let was = d.clone().turns;
        assert!(!d.fit(&heard("the weather is fine today and tomorrow")));
        assert!(!d.fit(&[]) && !Doc::default().fit(&heard("hei")));
        assert_eq!(d.turns, was);
    }

    #[test]
    fn hours_of_text_with_one_word_in_six_wrong_are_fitted_soon_and_right() {
        let mut dice = 7_u64;
        let mut roll = |n: u64| { dice ^= dice << 13; dice ^= dice >> 7; dice ^= dice << 17; dice % n };
        let words: Vec<String> = (0..40_000).map(|_| format!("w{}", (roll(3000) * roll(3000)) / 3000)).collect();
        let mut d = Doc::new(vec![], words.chunks(40).map(|c| Turn::heard(None, "", &c.iter().map(|w| (w.clone(), 0.0, 0.0, 1.0)).collect::<Vec<_>>())).collect());
        let heard: Vec<_> = words.iter().enumerate().filter_map(|(i, w)| match roll(18) { 0 => None, 1 | 2 => Some((format!("x{i}"), i as f64, i as f64 + 0.9)), _ => Some((w.clone(), i as f64, i as f64 + 0.9)) }).collect();
        let began = std::time::Instant::now();
        assert!(d.fit(&heard));
        assert!(began.elapsed().as_secs() < 5, "{:?}", began.elapsed());
        let all: Vec<f64> = d.turns.iter().flat_map(|t| t.words.iter().map(|w| w.start)).collect();
        assert!(all.windows(2).all(|w| w[0] <= w[1]));
        let off = all.iter().enumerate().filter(|(i, t)| (**t - *i as f64).abs() > 2.0).count();
        assert!(off < 400, "{off} of 40 000 are more than two words off");
    }
}
