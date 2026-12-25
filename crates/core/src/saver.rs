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
    /// Nothing has changed but where the user is.
    only_place: bool,
    /// Where earlier versions are kept, if they are.
    pub versions: Option<PathBuf>,
    /// Why the last save failed, until one succeeds.
    pub failed: Option<String>,
}

/// A save to be done, away from the window's thread.
pub struct Job { versions: Option<PathBuf>, path: PathBuf, known: Stamp, project: Project, version: u64, only_place: bool }
pub struct Done { version: u64, result: Result<(PathBuf, Stamp), String> }

impl Saver {
    /// For a transcript just read from `path`.
    pub fn new(path: PathBuf) -> Saver { crate::sweep(&path); Saver { known: stamp(&path), ..Saver::first(path) } }
    /// For one that has no file yet.  A file that is there all the same when it is saved is somebody else's.
    pub fn first(path: PathBuf) -> Saver { Saver { known: None, path, now: 0, saved: 0, under_way: false, only_place: false, versions: None, failed: None } }
    pub fn changed(&mut self) { self.now += 1; self.only_place = false }
    /// Where the user is has changed, and perhaps nothing else.  Worth keeping, but not worth a copy beside another's file.
    pub fn moved(&mut self) { if !self.unsaved() { self.now += 1; self.only_place = true } }
    pub fn under_way(&self) -> bool { self.under_way }
    pub fn unsaved(&self) -> bool { self.now != self.saved }

    /// The save to do now, if there is one (SaveBegins).
    pub fn begin(&mut self, project: &Project) -> Option<Job> {
        if self.under_way || !self.unsaved() { return None }
        self.under_way = true;
        Some(Job { versions: self.versions.clone(), path: self.path.clone(), known: self.known, project: project.copy(), version: self.now, only_place: self.only_place })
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
    /// A save that breaks is a save that failed: the window must hear of it either way.
    pub fn run(self) -> Done {
        let version = self.version;
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| self.write())).unwrap_or_else(|_| Done { version, result: Err(t("Something is wrong in Ravn")) })
    }
    fn write(self) -> Done {
        let theirs = stamp(&self.path) != self.known && self.path.exists();
        if theirs && self.only_place { return Done { version: self.version, result: Ok((self.path, self.known)) } }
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
    fn a_new_recording_never_takes_the_place_of_a_transcript_there_is() {
        let dir = tempfile::tempdir().unwrap();
        let (p, mut s) = some(dir.path());
        // The other window has got there first.
        fs::write(&s.path, "an hour of corrections").unwrap();
        s = Saver { now: 1, ..Saver::first(s.path) };
        let job = s.begin(&p).unwrap();
        s.end(job.run());
        assert_eq!(fs::read_to_string(dir.path().join("a.ravn")).unwrap(), "an hour of corrections");
        assert_eq!(s.path, dir.path().join("a (2).ravn"));
    }

    #[test]
    fn a_window_nobody_typed_in_leaves_no_old_copy() {
        let dir = tempfile::tempdir().unwrap();
        let (p, mut s) = some(dir.path());
        let job = s.begin(&p).unwrap();
        s.end(job.run());
        fs::write(&s.path, "corrected in the other window").unwrap();
        s.moved();
        let job = s.begin(&p).unwrap();
        assert!(!s.end(job.run()) && !s.unsaved());
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
        // But what is typed is kept, also when it comes after.
        s.moved();
        s.changed();
        let job = s.begin(&p).unwrap();
        assert!(s.end(job.run()));
    }

    #[test]
    fn two_that_write_at_once_do_not_write_in_each_others_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.ravn");
        std::thread::scope(|s| for n in 0..4u8 { let path = &path; s.spawn(move || for _ in 0..40 { write_atomic(path, &[n; 5000]).unwrap() }); });
        let all = fs::read(&path).unwrap();
        assert!(all.len() == 5000 && all.iter().all(|b| *b == all[0]));
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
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
