//! What the engine says while it listens to a recording: a line of JSON each.

use crate::{Doc, Turn};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Event {
    /// The recording can be read, and is this long.
    Opened { duration: f64 },
    /// Telling the voices apart, before the first words: how much is done, from 0 to 1.
    Voices { done: f64 },
    /// Somebody's turn.  Everything up to `heard` is transcribed, and will not be again.
    Turn { turn: Turn, heard: f64 },
    /// What the voices are like, by number, for those that said enough.  Only when asked for ([`crate::voices`]).
    Like { voices: Vec<(usize, Vec<f32>)> },
    /// Models are being downloaded: how many bytes, of how many.
    Fetching { done: u64, all: u64 },
    /// A piece of the outline of the sound, from this letter on ([`crate::waves`]).
    Waves { at: usize, letters: String },
    /// All of it is transcribed, or downloaded.
    Done,
    Failed { why: Why },
}

/// Why a recording could not be transcribed.  The window has the words for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Why {
    /// The file cannot be read at all.
    Unreadable,
    /// It is of a kind that is not known here.
    UnknownFormat,
    /// There is no sound in it.
    NoSound,
    /// A model is missing, or damaged.
    Models,
    /// The models could not be downloaded: no connection, or not to where they are.
    Offline,
    /// There is no room for them on the disk.
    Full,
}

impl Doc {
    /// Put a turn the engine has heard after everything there is.  What the user has done stays
    /// as it is, and can still be undone (spec: YoursStaysYours).
    pub fn hear(&mut self, mut turn: Turn, speaker_name: impl Fn(usize) -> String) -> crate::Change {
        turn.voice = turn.speaker;
        turn.speaker = turn.speaker.map(|v| self.voice(v, speaker_name));
        let at = self.turns.iter().map(|t| t.len() + 1).sum::<usize>().saturating_sub(1);
        let inserted = if self.turns.is_empty() { turn.text.clone() } else { format!("\n{}", turn.text) };
        self.turns.push(turn);
        crate::Change { at, removed: 0, inserted, cursor: at, looks: None }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn turn(speaker: usize, text: &str) -> Turn { Turn::heard(Some(speaker), "", &[(text.into(), 0.0, 1.0, 0.5)]) }

    #[test]
    fn what_is_heard_comes_after_what_is_corrected_and_both_can_be_undone_apart() {
        let mut d = Doc::default();
        let name = |n| format!("Speaker {n}");
        assert_eq!(d.hear(turn(0, "hei"), name).inserted, "hei");
        d.edit(0, 3, "Hei!");
        let c = d.hear(turn(1, "hallo"), name);
        assert_eq!((c.at, c.inserted.as_str()), (4, "\nhallo"));
        d.undo();
        assert_eq!(d.text(), "hei\nhallo");
        assert_eq!(d.speakers.len(), 2);
    }

    #[test]
    fn names_given_early_are_kept_when_somebody_new_speaks_and_after_undo() {
        let mut d = Doc::default();
        let name = |n| format!("Speaker {n}");
        d.hear(turn(0, "hei"), name);
        d.rename_speaker(0, "Kari", 0);
        d.hear(turn(1, "hallo"), name);
        d.undo();
        assert_eq!(d.speakers.iter().map(|s| s.name.as_str()).collect::<Vec<_>>(), ["Speaker 1", "Speaker 2"]);
        d.redo();
        assert_eq!(d.speakers.iter().map(|s| s.name.as_str()).collect::<Vec<_>>(), ["Kari", "Speaker 2"]);
    }

    #[test]
    fn what_the_user_says_about_people_holds_for_what_is_heard_later() {
        let mut d = Doc::default();
        let name = |n| format!("Speaker {n}");
        d.hear(turn(0, "a"), name);
        d.hear(turn(1, "b"), name);
        let who = |d: &Doc| d.turns.iter().map(|t| d.speakers[t.speaker.unwrap()].name.clone()).collect::<Vec<_>>();
        // The second voice is the first person after all, and somebody the engine has not heard is there too.
        d.rename_speaker(1, "speaker 1", 0);
        let ola = d.speaker_named("Ola");
        d.set_speaker(0..=0, Some(ola), 0);
        d.hear(turn(1, "c"), name);
        d.hear(turn(2, "d"), name);
        assert_eq!(who(&d), ["Ola", "Speaker 1", "Speaker 1", "Speaker 3"]);
        assert_eq!(d.people().len(), 3);
        // And after the file has been closed and opened.
        let mut d: Doc = serde_json::from_str(&serde_json::to_string(&d).unwrap()).unwrap();
        d.hear(turn(1, "e"), name);
        assert_eq!(who(&d).last().unwrap(), "Speaker 1");
    }

    #[test]
    fn a_line_reads_back_as_it_was_said() {
        for e in [Event::Opened { duration: 3.5 }, Event::Turn { turn: turn(0, "blåbær"), heard: 1.0 }, Event::Failed { why: Why::NoSound }] {
            assert_eq!(serde_json::from_str::<Event>(&serde_json::to_string(&e).unwrap()).unwrap(), e);
        }
    }
}
