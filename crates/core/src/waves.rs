//! The outline of a recording's sound, to draw as waves.
//!
//! The engine sends it a piece at a time as letters, one for the loudest point in each fiftieth of a
//! second: 32 steps of 2 decibels, from '0' for silence to 'O' for as loud as a file can hold.

/// How many letters there are to a second.
pub const A_SECOND: usize = 50;
const STEPS: usize = 32;

/// The letter for a loudest point, from 0 to 1.
pub fn letter(peak: f32) -> char {
    let step = if peak > 0.0 { (STEPS as f32 - 1.0 + 10.0 * peak.log10()).round().clamp(0.0, STEPS as f32 - 1.0) } else { 0.0 };
    (b'0' + step as u8) as char
}

#[derive(Default, Clone)]
pub struct Waves { steps: Vec<u8>, count: [usize; STEPS], heights: [f32; STEPS] }

impl Waves {
    /// Take in a piece that begins at a letter's number.
    pub fn add(&mut self, at: usize, letters: &str) {
        self.steps.resize(at, 0);
        self.steps.extend(letters.bytes().map(|b| b.saturating_sub(b'0').min(STEPS as u8 - 1)));
        self.count = [0; STEPS];
        for &s in &self.steps { self.count[s as usize] += 1 }
        // As loud as it gets, but for a door that slams: one in fifty of the letters with any sound is louder.
        let heard: usize = self.count[1..].iter().sum();
        let mut above = 0;
        let loud = (1..STEPS).rev().find(|&s| { above += self.count[s]; above * 50 > heard }).unwrap_or(STEPS - 1);
        for (s, h) in self.heights.iter_mut().enumerate() { *h = if s == 0 { 0.0 } else { 10_f32.powf((s as f32 - loud as f32) / 10.0).min(1.0).powf(0.7) } }
    }
    pub fn is_empty(&self) -> bool { self.steps.is_empty() }
    /// How high the waves are from a letter on, as letters again: from '0' to 'O', the highest there is.
    pub fn heights(&self, from: usize) -> String { self.steps[from.min(self.steps.len())..].iter().map(|&s| (b'0' + (self.heights[s as usize] * (STEPS - 1) as f32).round() as u8) as char).collect() }
    /// How many letters have come.
    pub fn len(&self) -> usize { self.steps.len() }
    /// How high the wave is between two times in seconds, from 0 to 1.  0 where nothing is known.
    pub fn height(&self, from: f64, to: f64) -> f32 {
        let at = |t: f64| ((t.max(0.0) * A_SECOND as f64) as usize).min(self.steps.len());
        let (a, z) = (at(from), if to <= 0.0 { 0 } else { at(to).max(at(from) + 1).min(self.steps.len()) });
        let Some(part) = self.steps.get(a..z).filter(|p| !p.is_empty()) else { return 0.0 };
        let heights = part.iter().map(|&s| self.heights[s as usize]);
        // Over many seconds the loudest point says nothing, as it is as loud everywhere: how loud it is on the whole does.
        if part.len() > A_SECOND { (heights.sum::<f32>() / part.len() as f32 * 1.6).min(1.0) } else { heights.fold(0.0, f32::max) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn waves_are_as_high_in_a_quiet_recording_as_in_a_loud_one() {
        for loud in [1.0, 0.02] {
            let mut w = Waves::default();
            let half: String = (0..100).map(|i| letter(if i < 50 { loud } else { loud / 4.0 })).collect();
            w.add(0, &half);
            w.add(100, &"0".repeat(100));
            assert!(w.height(0.0, 0.5) > 0.95 && (0.2..0.6).contains(&w.height(1.2, 1.5)), "{} {}", w.height(0.0, 0.5), w.height(1.2, 1.5));
            assert_eq!((w.height(2.5, 3.0), w.len()), (0.0, 200));
        }
    }

    #[test]
    fn there_is_nothing_outside_the_recording() {
        let mut w = Waves::default();
        assert_eq!((w.height(0.0, 1.0), w.is_empty()), (0.0, true));
        w.add(0, "OOOOO");
        assert_eq!((w.height(-3.0, -1.0), w.height(-1.0, 0.0), w.height(5.0, 6.0)), (0.0, 0.0, 0.0));
        assert!(w.height(-0.5, 0.05) > 0.9);
        assert_eq!(w.heights(3), "OO");
        // A piece that comes again takes the place of what was there; one that is silent is silent.
        w.add(0, "00");
        assert_eq!((w.len(), w.height(0.0, 1.0)), (2, 0.0));
        assert_eq!((letter(0.0), letter(1.0), letter(2.0), letter(1e-9)), ('0', 'O', 'O', '0'));
    }
}
