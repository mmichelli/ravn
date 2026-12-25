//! A transcript on disk: one `.ravn` file beside its recording.
//!
//! Beside it, because where a recording may be kept is often decided by
//! somebody else (an ethics board, an employer), and what was said in it
//! belongs under the same rule.  The recording itself is never written to.

use crate::{write_atomic, Doc};
use serde::{Deserialize, Serialize};
use std::{fs, path::{Path, PathBuf}};

pub const EXTENSION: &str = "ravn";
/// The layout of the file.  A newer one than this is not opened, so that nothing in it is lost.
const LAYOUT: u32 = 1;

/// The kinds of recording the engine reads, by the ends of their names.
pub const MEDIA: &[&str] = &["mp3", "m4a", "mp4", "wav", "flac", "ogg", "oga", "opus", "webm", "mkv", "mov", "aac", "aif", "aiff", "caf", "m4b", "m4v", "mka"];

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Project {
    ravn: u32,
    /// The recording: from the folder of this file when it is in it, else the whole path.
    pub media: PathBuf,
    pub duration: f64,
    /// How far the recording is transcribed, in seconds.  Less than `duration` when it was interrupted.
    #[serde(default)]
    pub heard: f64,
    /// The engine has said that it is done.
    #[serde(default)]
    pub finished: bool,
    /// The text came without times, and has only guesses until it has been fitted to the recording.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub untimed: bool,
    /// What the user said is spoken, and how many people there are (0: not known).
    #[serde(default)]
    pub languages: Vec<String>,
    #[serde(default)]
    pub people: usize,
    /// Where the user was, in characters and in seconds.
    #[serde(default)]
    pub cursor: usize,
    #[serde(default)]
    pub time: f64,
    /// How far the user has said it is checked, in seconds.
    #[serde(default)]
    pub checked: f64,
    #[serde(flatten)]
    pub doc: Doc,
}

#[derive(Debug, PartialEq)]
pub enum Error {
    /// The file cannot be read or written: the system's reason.
    Disk(String),
    /// It is not a transcript, or a damaged one.
    NotOurs,
    /// It was made by a newer Ravn.
    Newer,
}

impl Project {
    pub fn new(media: &Path, duration: f64) -> Project { Project { ravn: LAYOUT, media: media.into(), duration, ..Project::default() } }

    /// Where the transcript of a recording goes: beside it, under its name.  A recording
    /// with the same name in another format keeps its own.
    pub fn beside(media: &Path) -> PathBuf {
        let plain = media.with_extension(EXTENSION);
        match Project::load(&plain) {
            Ok(other) if other.recording(&plain).file_name() == media.file_name() => plain,
            _ if !plain.exists() => plain,
            _ => {
                let mut name = media.file_name().unwrap_or_default().to_os_string();
                name.push(".");
                name.push(EXTENSION);
                media.with_file_name(name)
            }
        }
    }

    pub fn load(path: &Path) -> Result<Project, Error> {
        let bytes = fs::read(path).map_err(|e| Error::Disk(e.to_string()))?;
        #[derive(Deserialize)]
        struct Layout { ravn: u32 }
        if serde_json::from_slice::<Layout>(&bytes).map_err(|_| Error::NotOurs)?.ravn > LAYOUT { return Err(Error::Newer) }
        serde_json::from_slice(&bytes).map_err(|_| Error::NotOurs)
    }

    /// The file's bytes.  Apart from writing them, so that the disk is waited for off the window's thread.
    pub fn bytes(&self, path: &Path) -> Vec<u8> {
        let media = match (self.media.parent(), path.parent()) {
            (Some(a), Some(b)) if a == b => self.media.file_name().map(PathBuf::from).unwrap_or_default(),
            _ => self.media.clone(),
        };
        #[derive(Serialize)]
        struct Out<'a> { #[serde(flatten)] p: &'a Project, }
        let mut value = serde_json::to_value(Out { p: self }).expect("a transcript can be written");
        value["media"] = media.to_string_lossy().into();
        value["ravn"] = LAYOUT.into();
        serde_json::to_vec(&value).expect("a transcript can be written")
    }

    /// Give the words the times they were heard at.  False when it is another recording, and then nothing is changed.
    pub fn fit(&mut self, heard: &[(String, f64, f64)]) -> bool {
        // How far it is checked is kept as a time: it is the turn that counts.
        let checked = self.doc.turns.iter().take_while(|t| self.checked > 0.0 && t.ends() <= self.checked + 0.01).count();
        if !self.doc.fit(heard) { return false }
        self.checked = checked.checked_sub(1).map_or(0.0, |i| self.doc.turns[i].ends());
        self.untimed = false;
        true
    }

    pub fn save(&self, path: &Path) -> Result<(), Error> { write_atomic(path, &self.bytes(path)).map_err(|e| Error::Disk(e.to_string())) }

    /// Where the recording is, for a transcript at `path`.
    pub fn recording(&self, path: &Path) -> PathBuf {
        if self.media.is_absolute() {
            // The folder was moved with both in it.
            let near = path.with_file_name(self.media.file_name().unwrap_or_default());
            if !self.media.exists() && near.exists() { return near }
            return self.media.clone();
        }
        path.parent().unwrap_or(Path::new("")).join(&self.media)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Speaker, Turn};

    fn some() -> Project {
        let turn = Turn::heard(Some(0), "no", &[("Hei".into(), 0.0, 0.4, 0.9), ("Tromsø".into(), 0.5, 1.0, 0.3)]);
        Project { doc: Doc::new(vec![Speaker::from("Kari")], vec![turn]), checked: 0.5, ..Project::new(Path::new("/x/a.mp3"), 12.0) }
    }

    #[test]
    fn what_is_saved_is_what_is_opened_wherever_the_folder_goes() {
        let dir = tempfile::tempdir().unwrap();
        let (media, file) = (dir.path().join("intervju.mp3"), dir.path().join("intervju.ravn"));
        fs::write(&media, "x").unwrap();
        let p = Project { media: media.clone(), ..some() };
        p.save(&file).unwrap();
        let back = Project::load(&file).unwrap();
        assert_eq!((back.doc.turns.clone(), back.doc.speakers.clone(), back.checked), (p.doc.turns, p.doc.speakers, 0.5));
        assert_eq!(back.recording(&file), media);
        assert!(!fs::read_to_string(&file).unwrap().contains(dir.path().to_str().unwrap()), "no path of this computer in it");
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 2, "nothing left behind");
    }

    #[test]
    fn a_file_of_a_newer_version_or_of_something_else_is_left_alone() {
        let dir = tempfile::tempdir().unwrap();
        let f = dir.path().join("a.ravn");
        fs::write(&f, r#"{"ravn":2,"new":"things"}"#).unwrap();
        assert_eq!(Project::load(&f).unwrap_err(), Error::Newer);
        fs::write(&f, "hello").unwrap();
        assert_eq!(Project::load(&f).unwrap_err(), Error::NotOurs);
    }

    #[test]
    fn two_recordings_of_one_name_have_a_transcript_each() {
        let dir = tempfile::tempdir().unwrap();
        let (a, b) = (dir.path().join("a.mp3"), dir.path().join("a.wav"));
        Project::new(&a, 1.0).save(&Project::beside(&a)).unwrap();
        assert_eq!(Project::beside(&a), dir.path().join("a.ravn"));
        assert_eq!(Project::beside(&b), dir.path().join("a.wav.ravn"));
    }
}
