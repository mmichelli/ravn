//! What Ravn knows about a transcript, on every platform.  The windows draw
//! what is here and send back what the user did; nothing in this crate knows
//! about a screen, and nothing in it opens a network connection.
pub mod align;
pub mod doc;
pub mod engine;
pub mod export;
pub mod find;
pub mod project;
pub mod hands;
pub mod import;
pub mod keys;
pub mod look;
pub mod models;
pub mod saver;
pub mod settings;
pub mod versions;
pub mod voices;
pub mod waves;
pub mod words;

pub use doc::{Change, Doc, Speaker, Turn, Word};
pub use project::Project;

use std::{fs, io::Write, path::Path};

/// A time as it is read: "3:07", or "1:02:09" from the first hour on.
pub fn clock(seconds: f64) -> String {
    let s = seconds.max(0.0) as u64;
    if s >= 3600 { format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60) } else { format!("{}:{:02}", s / 60, s % 60) }
}

/// Take away what a crash left half written beside a file: nobody writes for as long as a minute.
pub(crate) fn sweep(path: &Path) {
    let Some(name) = path.file_name().map(|n| format!("{}.", n.to_string_lossy())) else { return };
    let folder = path.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
    for e in fs::read_dir(folder).into_iter().flatten().flatten() {
        let file = e.file_name().to_string_lossy().into_owned();
        let ours = file.strip_prefix(&name).and_then(|r| r.strip_suffix(".part")).is_some_and(|m| !m.is_empty() && m.chars().all(|c| c.is_ascii_digit() || c == '-'));
        let old = || e.metadata().and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).is_some_and(|d| d.as_secs() > 60);
        if ours && old() { let _ = fs::remove_file(e.path()); }
    }
}

/// A path in a file of ours.  One that is not Unicode (a name from an old zip file) is kept as its bytes, or it could not be found again.
pub(crate) mod path_text {
    use serde::{Deserialize, Deserializer, Serialize, Serializer};
    use std::path::{Path, PathBuf};
    #[derive(Serialize, Deserialize)]
    #[serde(untagged)]
    enum Text { Whole(String), Bytes(Vec<u8>) }
    fn text(p: &Path) -> Text {
        #[cfg(unix)]
        if p.to_str().is_none() { return Text::Bytes(std::os::unix::ffi::OsStrExt::as_bytes(p.as_os_str()).into()) }
        Text::Whole(p.to_string_lossy().into_owned())
    }
    fn path(t: Text) -> PathBuf {
        match t {
            Text::Whole(s) => s.into(),
            #[cfg(unix)]
            Text::Bytes(b) => PathBuf::from(<std::ffi::OsString as std::os::unix::ffi::OsStringExt>::from_vec(b)),
            #[cfg(not(unix))]
            Text::Bytes(b) => String::from_utf8_lossy(&b).into_owned().into(),
        }
    }
    pub fn serialize<S: Serializer>(p: &Path, s: S) -> Result<S::Ok, S::Error> { text(p).serialize(s) }
    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<PathBuf, D::Error> { Text::deserialize(d).map(path) }
    pub mod all {
        use super::*;
        pub fn serialize<S: Serializer>(p: &[PathBuf], s: S) -> Result<S::Ok, S::Error> { p.iter().map(|p| text(p)).collect::<Vec<_>>().serialize(s) }
        pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<PathBuf>, D::Error> { Ok(Vec::<Text>::deserialize(d)?.into_iter().map(path).collect()) }
    }
}

/// Write a file so that a crash leaves either what was there or what is new, never half of each.
pub fn write_atomic(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let real = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let mut name = real.file_name().unwrap_or_default().to_os_string();
    // Another window may be writing the same file at this moment.
    static NTH: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    name.push(format!(".{}-{}.part", std::process::id(), NTH.fetch_add(1, std::sync::atomic::Ordering::Relaxed)));
    let part = real.with_file_name(name);
    let write = || -> std::io::Result<()> {
        let mut f = fs::File::create(&part)?;
        if let Ok(before) = fs::metadata(&real) { f.set_permissions(before.permissions())? }
        f.write_all(bytes)?;
        f.sync_all()
    };
    write().and_then(|()| fs::rename(&part, &real)).inspect_err(|_| { let _ = fs::remove_file(&part); })
}
