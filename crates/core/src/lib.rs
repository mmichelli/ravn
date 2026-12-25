//! What Ravn knows about a transcript, on every platform.  The windows draw
//! what is here and send back what the user did; nothing in this crate knows
//! about a screen, and nothing in it opens a network connection.
pub mod align;
pub mod doc;
pub mod engine;
pub mod export;
pub mod find;
pub mod project;
pub mod import;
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

/// Write a file so that a crash leaves either what was there or what is new, never half of each.
pub fn write_atomic(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let real = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let mut name = real.file_name().unwrap_or_default().to_os_string();
    name.push(".part");
    let part = real.with_file_name(name);
    let write = || -> std::io::Result<()> {
        let mut f = fs::File::create(&part)?;
        if let Ok(before) = fs::metadata(&real) { f.set_permissions(before.permissions())? }
        f.write_all(bytes)?;
        f.sync_all()
    };
    write().and_then(|()| fs::rename(&part, &real)).inspect_err(|_| { let _ = fs::remove_file(&part); })
}
