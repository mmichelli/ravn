//! The voices the user has asked Ravn to know again: a name, and numbers that say what the voice is like.
//!
//! It is not sound, and nothing that was said can be got from it, but it does point out a person.  So it is
//! made only when the user asks, kept only in Ravn's own folder, and never put in a transcript or an export.

use crate::{engine::{Event, Why}, saver, words::{fill, t}};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, path::Path};

/// Less speech than this, in seconds, says too little about a voice.
pub const ENOUGH: f64 = 5.0;
/// More than this makes no difference.
const PLENTY: f64 = 30.0;
/// How like a known voice one must be to get its name, and how much liker than anybody else.
const LIKE: f32 = 0.6;
const CLEARLY: f32 = 0.1;

#[derive(Debug, Default, Clone, PartialEq, Serialize, Deserialize)]
pub struct Voices { known: BTreeMap<String, Vec<f32>> }

impl Voices {
    pub fn load(dir: &Path) -> Voices { std::fs::read(dir.join("voices.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default() }
    /// Change what is kept, from what is there now: another window may have learned a voice.
    pub fn change(dir: &Path, what: impl FnOnce(&mut Voices)) -> std::io::Result<Voices> {
        let mut v = Voices::load(dir);
        what(&mut v);
        std::fs::create_dir_all(dir)?;
        crate::write_atomic(&dir.join("voices.json"), &serde_json::to_vec(&v).expect("voices can be written"))?;
        Ok(v)
    }
    fn key(&self, name: &str) -> Option<String> { self.known.keys().find(|k| k.to_lowercase() == name.trim().to_lowercase()).cloned() }
    pub fn knows(&self, name: &str) -> bool { self.key(name).is_some() }
    pub fn names(&self) -> Vec<String> { self.known.keys().cloned().collect() }
    pub fn is_empty(&self) -> bool { self.known.is_empty() }
    pub fn learn(&mut self, name: &str, like: Vec<f32>) { self.forget(name); self.known.insert(name.trim().into(), like); }
    pub fn forget(&mut self, name: &str) { if let Some(k) = self.key(name) { self.known.remove(&k); } }

    /// Whose these voices are.  Each name goes to one voice at most, and a voice nobody is clearly like gets none.
    pub fn whose(&self, voices: &[(usize, Vec<f32>)]) -> BTreeMap<usize, String> {
        let mut out = BTreeMap::new();
        for (name, like) in &self.known {
            // The voice most like this one.
            let Some((voice, near)) = voices.iter().map(|(n, v)| (*n, v, alike(like, v))).max_by(|a, b| a.2.total_cmp(&b.2)).map(|(n, v, near)| ((n, v), near)) else { continue };
            let others = self.known.iter().filter(|(n, _)| *n != name).map(|(_, l)| alike(l, voice.1)).fold(-1.0, f32::max);
            if near >= LIKE && near >= others + CLEARLY { out.insert(voice.0, name.clone()); }
        }
        out
    }
}

/// Whether somebody has a name, and not only a number.
pub fn named(name: &str) -> bool { !name.ends_with(|c: char| c.is_ascii_digit()) }

/// The stretches, as the engine is told them.
pub fn places(said: &[(f64, f64)]) -> String { best(said).iter().map(|(a, z)| format!("{a:.3}-{z:.3}")).collect::<Vec<_>>().join(",") }

/// Keep what the engine said a voice is like: what is known now, and what to tell the user.
pub fn learned(dir: &Path, name: &str, said: Option<Event>) -> Result<(Voices, String), String> {
    match said {
        Some(Event::Like { mut voices }) if !voices.is_empty() => {
            let v = Voices::change(dir, |v| v.learn(name, voices.remove(0).1)).map_err(|e| saver::why(&e))?;
            Ok((v, fill("Ravn will know the voice of {name} in later recordings.", &[("name", &name)])))
        }
        // Too short to be sound at all, or to say anything.
        Some(Event::Like { .. } | Event::Failed { why: Why::NoSound }) => Err(fill("{name} says too little here to learn the voice from.", &[("name", &name)])),
        Some(Event::Failed { why: Why::Models }) => Err(t("A speech model is damaged or missing.")),
        _ => Err(t("The recording cannot be read.")),
    }
}

/// From -1 to 1: 1 is the same.
pub fn alike(a: &[f32], b: &[f32]) -> f32 {
    if a.len() != b.len() { return -1.0 }
    let dot = |a: &[f32], b: &[f32]| a.iter().zip(b).map(|(x, y)| x * y).sum::<f32>();
    let long = (dot(a, a) * dot(b, b)).sqrt();
    if long > 0.0 { dot(a, b) / long } else { -1.0 }
}

/// The stretches to learn a voice from: the longest ones, until there is plenty, in the order they come.
pub fn best(said: &[(f64, f64)]) -> Vec<(f64, f64)> {
    let mut by_length: Vec<(f64, f64)> = said.iter().copied().filter(|s| s.1 > s.0).collect();
    by_length.sort_by(|a, b| (b.1 - b.0).total_cmp(&(a.1 - a.0)));
    let mut left = PLENTY;
    let mut out: Vec<(f64, f64)> = by_length.into_iter().map_while(|(a, z)| { if left <= 0.0 { return None } let z = z.min(a + left); left -= z - a; Some((a, z)) }).collect();
    out.sort_by(|a, b| a.0.total_cmp(&b.0));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_goes_to_one_voice_and_only_when_it_is_clear() {
        let mut v = Voices::default();
        v.learn("Kari", vec![1.0, 0.0, 0.0]);
        v.learn("Ola", vec![0.0, 1.0, 0.0]);
        let whose = |voices: &[(usize, Vec<f32>)]| v.whose(voices).into_iter().collect::<Vec<_>>();
        assert_eq!(whose(&[(0, vec![0.1, 0.9, 0.0]), (1, vec![0.9, 0.0, 0.1])]), [(0, "Ola".to_string()), (1, "Kari".to_string())]);
        assert_eq!(whose(&[(0, vec![0.8, 0.1, 0.3]), (3, vec![0.9, 0.0, 0.0])]), [(3, "Kari".to_string())], "the one most like her");
        assert_eq!(whose(&[(0, vec![0.7, 0.7, 0.0])]), [], "as like the one as the other");
        assert_eq!(whose(&[(0, vec![0.1, 0.0, 1.0])]), [], "like nobody");
        assert_eq!(whose(&[(0, vec![1.0])]), [], "from another model");
    }

    #[test]
    fn it_is_kept_and_forgotten() {
        let dir = tempfile::tempdir().unwrap();
        let like = || Some(Event::Like { voices: vec![(0, vec![0.5, 0.25])] });
        learned(dir.path(), "Kari", like()).unwrap();
        learned(dir.path(), "kari ", like()).unwrap();
        assert_eq!(Voices::load(dir.path()).names(), ["kari"], "one person, however it is written");
        assert!(learned(dir.path(), "Ola", Some(Event::Like { voices: vec![] })).is_err(), "too little was said");
        assert!(learned(dir.path(), "Ola", None).is_err(), "the engine broke off");
        Voices::change(dir.path(), |v| v.forget("KARI")).unwrap();
        assert!(Voices::load(dir.path()).is_empty());
    }

    #[test]
    fn a_voice_is_learned_from_the_longest_stretches() {
        assert_eq!(best(&[(0.0, 1.0), (5.0, 25.0), (30.0, 45.0), (50.0, 50.0)]), [(5.0, 25.0), (30.0, 40.0)]);
        assert_eq!(places(&[(1.0, 2.5)]), "1.000-2.500");
        assert_eq!((named("Kari"), named("Speaker 2")), (true, false));
    }
}
