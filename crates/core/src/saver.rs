//! Saving in the background, by the rules of `spec/Ravn.tla`: one save at a time, never an older
//! version over a newer, a failed one tried again, and nothing of another program's written over.

use crate::words::t;
use crate::{project::Project, write_atomic};
use std::{fs, path::{Path, PathBuf}, time::SystemTime};

/// How a file looked when we last read or wrote it.
type Stamp = Option<(SystemTime, u64)>;
fn stamp(path: &Path) -> Stamp { fs::metadata(path).ok().map(|m| (m.modified().unwrap_or(SystemTime::UNIX_EPOCH), m.len())) }

#[derive(Debug)]
pub struct Saver {
    pub path: PathBuf,
    known: Stamp,
    /// Counts what the user and the engine have done; and how much of it is on disk.
    now: u64,
    saved: u64,
    under_way: bool,
    /// Where earlier versions are kept, if they are.
    pub versions: Option<PathBuf>,
    /// Why the last save failed, until one succeeds.
    pub failed: Option<String>,
}

/// A save to be done, away from the window's thread.
pub struct Job { versions: Option<PathBuf>, path: PathBuf, known: Stamp, project: Project, version: u64 }
pub struct Done { version: u64, result: Result<(PathBuf, Stamp), String> }

impl Saver {
    /// For a transcript just read from `path`, or about to be written there for the first time.
    pub fn new(path: PathBuf) -> Saver { Saver { known: stamp(&path), path, now: 0, saved: 0, under_way: false, versions: None, failed: None } }
    pub fn changed(&mut self) { self.now += 1 }
    pub fn unsaved(&self) -> bool { self.now != self.saved }

    /// The save to do now, if there is one (SaveBegins).
    pub fn begin(&mut self, project: &Project) -> Option<Job> {
        if self.under_way || !self.unsaved() { return None }
        self.under_way = true;
        Some(Job { versions: self.versions.clone(), path: self.path.clone(), known: self.known, project: project.clone(), version: self.now })
    }

    /// What came of it (SaveEnds, SaveFails).  True when the transcript now has another file than before.
    pub fn end(&mut self, done: Done) -> bool {
        self.under_way = false;
        match done.result {
            Ok((path, known)) => {
                let moved = path != self.path;
                (self.path, self.known, self.saved, self.failed) = (path, known, done.version, None);
                moved
            }
            Err(why) => { self.failed = Some(why); false }
        }
    }
}

impl Job {
    pub fn run(self) -> Done {
        let theirs = stamp(&self.path) != self.known && self.path.exists();
        let path = if theirs { free(&self.path) } else { self.path.clone() };
        // A version that cannot be kept is no reason not to save.
        if let Some(dir) = self.versions.as_ref().filter(|_| !theirs) { let _ = crate::versions::keep(dir, &path); }
        let result = write_atomic(&path, &self.project.bytes(&path)).map_err(|e| why(&e)).map(|()| { let s = stamp(&path); (path, s) });
        Done { version: self.version, result }
    }
}

/// What went wrong with a file, in the user's words and language.
pub fn why(e: &std::io::Error) -> String {
    use std::io::ErrorKind::*;
    match e.kind() {
        PermissionDenied | ReadOnlyFilesystem => t("The folder can't be written to"),
        StorageFull | QuotaExceeded => t("The disk is full"),
        NotFound => t("The folder is gone"),
        // The computer's own words for it, without its number.
        _ => { let said = e.to_string(); said.split(" (os error").next().unwrap_or_default().to_string() }
    }
}

/// A name nobody has, beside one that is taken: "interview (2).ravn".
pub fn free(path: &Path) -> PathBuf {
    let stem = path.file_stem().unwrap_or_default().to_string_lossy().into_owned();
    let end = path.extension().map(|e| format!(".{}", e.to_string_lossy())).unwrap_or_default();
    (2..).map(|n| path.with_file_name(format!("{stem} ({n}){end}"))).find(|p| !p.exists()).expect("there are more numbers than files")
}

#[cfg(test)]
mod tests {
    #[test]
    fn what_went_wrong_is_said_without_numbers() {
        // No access, no space, no folder, too many files open.
        assert_eq!([13, 28, 2].map(|n| super::why(&std::io::Error::from_raw_os_error(n))), ["The folder can't be written to", "The disk is full", "The folder is gone"]);
        assert!(!super::why(&std::io::Error::from_raw_os_error(24)).contains("os error"));
    }

    use super::*;

    fn some(dir: &Path) -> (Project, Saver) {
        let mut p = Project::new(&dir.join("a.mp3"), 9.0);
        p.doc.edit(0, 0, "hei");
        let mut s = Saver::new(dir.join("a.ravn"));
        s.changed();
        (p, s)
    }

    #[test]
    fn what_is_typed_during_a_save_is_saved_after_it() {
        let dir = tempfile::tempdir().unwrap();
        let (mut p, mut s) = some(dir.path());
        let job = s.begin(&p).unwrap();
        p.doc.edit(3, 0, " du");
        s.changed();
        assert!(s.begin(&p).is_none(), "one at a time");
        s.end(job.run());
        assert!(s.unsaved());
        let job = s.begin(&p).unwrap();
        s.end(job.run());
        assert!(!s.unsaved() && s.begin(&p).is_none());
        assert_eq!(Project::load(&s.path).unwrap().doc.text(), "hei du");
    }

    #[test]
    fn a_file_another_program_changed_is_left_and_ours_goes_beside_it() {
        let dir = tempfile::tempdir().unwrap();
        let (mut p, mut s) = some(dir.path());
        let job = s.begin(&p).unwrap();
        s.end(job.run());
        fs::write(&s.path, "something of theirs").unwrap();
        p.doc.edit(0, 0, "x");
        s.changed();
        let job = s.begin(&p).unwrap();
        assert!(s.end(job.run()), "the user is to be told");
        assert_eq!(fs::read_to_string(dir.path().join("a.ravn")).unwrap(), "something of theirs");
        assert_eq!(s.path, dir.path().join("a (2).ravn"));
        assert_eq!(Project::load(&s.path).unwrap().doc.text(), "xhei");
    }

    #[test]
    fn a_failed_save_is_told_and_tried_again() {
        let dir = tempfile::tempdir().unwrap();
        let (p, mut s) = some(&dir.path().join("gone"));
        let job = s.begin(&p).unwrap();
        s.end(job.run());
        assert!(s.failed.is_some() && s.unsaved());
        fs::create_dir(dir.path().join("gone")).unwrap();
        let job = s.begin(&p).unwrap();
        s.end(job.run());
        assert!(s.failed.is_none() && !s.unsaved());
    }
}
