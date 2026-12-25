//! The same people from one part of a recording to the next.
//!
//! Voices are told apart within a part, and numbered there.  Here those numbers become one for each
//! person in the whole recording, by what the voices are like.

use ravn_core::voices::alike;

/// How like somebody a voice must be to be the same person, and how like when it says too little to be sure.
pub const SAME: f32 = 0.5;
/// A voice that says less than this in a part, in seconds, is not taken for somebody new.
pub const LITTLE: f64 = 4.0;
/// And joins nobody it is less like than this.
pub const FAINT: f32 = 0.3;

#[derive(Default)]
struct Person { like: Vec<f32>, seconds: f64 }

/// Everybody heard so far, by number.
pub struct People { all: Vec<Person>, most: Option<usize>, pub same: f32 }

/// A voice in a part: how long it speaks, and what it is like when that can be said.
pub type Voice = (f64, Option<Vec<f32>>);

impl People {
    /// `most` is how many there are, when the user has said so.
    pub fn new(most: Option<usize>, same: f32) -> People { People { all: Vec::new(), most, same } }
    pub fn count(&self) -> usize { self.all.len() }

    /// Somebody the user has seen and maybe put right: keeps the number, whatever the voice is like.
    pub fn before(&mut self, number: usize, seconds: f64, like: Option<Vec<f32>>) {
        while self.all.len() <= number { self.all.push(Person::default()) }
        if let Some(like) = like { self.all[number].hear(seconds, &like) }
    }

    /// Who each voice of a part is.  They come in the order they are first heard, and so are new people numbered.
    pub fn who(&mut self, voices: &[Voice]) -> Vec<Option<usize>> {
        let mut who = vec![None; voices.len()];
        // First those who are somebody we know, the most alike first; what they are like is settled before anybody is new.
        let mut order: Vec<usize> = (0..voices.len()).collect();
        order.sort_by(|&a, &b| voices[b].0.total_cmp(&voices[a].0));
        let mut new = Vec::new();
        for &v in &order {
            let (seconds, Some(like)) = &voices[v] else { continue };
            let near = self.nearest(like, &new);
            let full = self.most.is_some_and(|m| self.count() + new.len() >= m);
            let little = *seconds < LITTLE;
            match near {
                Some((p, how)) if how >= self.same || (little && how >= FAINT) || (full && !little) => {
                    who[v] = Some(p);
                    if how >= self.same { if p < self.all.len() { self.all[p].hear(*seconds, like) } else { new[p - self.all.len()].1.hear(*seconds, like) } }
                }
                _ if little || full => {}
                _ => { who[v] = Some(self.all.len() + new.len()); let mut p = Person::default(); p.hear(*seconds, like); new.push((v, p)) }
            }
        }
        // The new ones, as they are first heard.
        let first = |n: usize| who.iter().position(|w| *w == Some(n)).unwrap_or(usize::MAX);
        let old = self.all.len();
        let mut heard: Vec<usize> = (0..new.len()).collect();
        heard.sort_by_key(|&n| first(old + n));
        let who = who.iter().map(|w| w.map(|n| if n < old { n } else { old + heard.iter().position(|&h| h == n - old).expect("all are there") })).collect();
        let mut new: Vec<Option<Person>> = new.into_iter().map(|(_, p)| Some(p)).collect();
        for h in heard { self.all.extend(new[h].take()) }
        who
    }

    fn nearest(&self, like: &[f32], new: &[(usize, Person)]) -> Option<(usize, f32)> {
        self.all.iter().chain(new.iter().map(|n| &n.1)).enumerate().filter(|(_, p)| p.seconds > 0.0).map(|(n, p)| (n, alike(&p.like, like))).max_by(|a, b| a.1.total_cmp(&b.1))
    }
}

impl Person {
    /// What somebody is like is the mean of all that was heard, by how long it was.
    fn hear(&mut self, seconds: f64, like: &[f32]) {
        let long = like.iter().map(|x| x * x).sum::<f32>().sqrt().max(f32::MIN_POSITIVE);
        if self.like.len() != like.len() { (self.like, self.seconds) = (vec![0.0; like.len()], 0.0) }
        for (a, b) in self.like.iter_mut().zip(like) { *a += b / long * seconds as f32 }
        self.seconds += seconds;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const KARI: [f32; 3] = [1.0, 0.0, 0.0];
    const OLA: [f32; 3] = [0.0, 1.0, 0.0];
    const PER: [f32; 3] = [0.0, 0.0, 1.0];
    fn v(seconds: f64, like: [f32; 3]) -> Voice { (seconds, Some(like.to_vec())) }

    #[test]
    fn the_same_people_have_the_same_numbers_in_every_part() {
        let mut p = People::new(None, SAME);
        assert_eq!(p.who(&[v(20.0, KARI), v(60.0, OLA)]), [Some(0), Some(1)], "as they are first heard, not by how much they say");
        assert_eq!(p.who(&[v(50.0, [0.1, 0.9, 0.2]), v(40.0, PER), v(9.0, KARI)]), [Some(1), Some(2), Some(0)]);
    }

    #[test]
    fn a_voice_that_says_little_is_nobody_new() {
        let mut p = People::new(None, SAME);
        p.who(&[v(60.0, KARI)]);
        assert_eq!(p.who(&[v(3.0, OLA), v(3.0, [0.4, 0.8, 0.0]), (1.0, None)]), [None, Some(0), None]);
        assert_eq!(p.count(), 1);
    }

    #[test]
    fn there_are_never_more_than_the_user_said() {
        let mut p = People::new(Some(2), SAME);
        assert_eq!(p.who(&[v(60.0, KARI), v(50.0, OLA), v(20.0, [0.3, 0.1, 0.9])]), [Some(0), Some(1), Some(0)]);
        assert_eq!((p.who(&[v(60.0, PER)])[0].is_some(), p.count()), (true, 2));
    }

    #[test]
    fn those_from_before_a_stop_keep_their_numbers() {
        let mut p = People::new(None, SAME);
        p.before(0, 20.0, Some(OLA.to_vec()));
        p.before(1, 0.0, None);
        p.before(2, 9.0, Some(KARI.to_vec()));
        assert_eq!(p.who(&[v(60.0, KARI), v(60.0, PER), v(60.0, OLA)]), [Some(2), Some(3), Some(0)]);
    }
}
