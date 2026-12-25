//! Earlier versions of a transcript, for the day after a mistake: undo ends when the window closes.
//! They are kept among Ravn's own files and not beside the recording, where they would be in the way.

use std::{fs, path::{Path, PathBuf}, time::{Duration, SystemTime, UNIX_EPOCH}};

/// At least this long between two versions, and no more versions than this.
const EVERY: Duration = Duration::from_secs(3600);
const MOST: usize = 40;

/// The folder for a transcript's versions: by its whole path, so that two called "interview" have one each.
fn folder(all: &Path, file: &Path) -> PathBuf {
    // FNV-1a: the same in every version of Rust, which the standard library's does not promise.
    let hash = file.as_os_str().as_encoded_bytes().iter().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| (h ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3));
    all.join(format!("{}-{hash:016x}", file.file_stem().unwrap_or_default().to_string_lossy()))
}

/// The versions there are, the latest first: when, in seconds since 1970, and the file.
pub fn all(dir: &Path, file: &Path) -> Vec<(u64, PathBuf)> {
    let mut all: Vec<_> = fs::read_dir(folder(dir, file)).into_iter().flatten().flatten().filter_map(|e| Some((e.path().file_stem()?.to_str()?.parse().ok()?, e.path()))).collect();
    all.sort_by(|a: &(u64, PathBuf), b| b.cmp(a));
    all
}

/// Before `file` is written over: keep what is in it, unless something was kept within the hour.
pub fn keep(dir: &Path, file: &Path) -> std::io::Result<()> {
    let Ok(was) = fs::metadata(file).and_then(|m| m.modified()) else { return Ok(()) };
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
    let have = all(dir, file);
    if have.first().is_some_and(|v| now.saturating_sub(v.0) < EVERY.as_secs()) { return Ok(()) }
    let to = folder(dir, file);
    fs::create_dir_all(&to)?;
    fs::copy(file, to.join(format!("{}.ravn", was.duration_since(UNIX_EPOCH).unwrap_or_default().as_secs())))?;
    for (_, old) in have.iter().skip(MOST - 1) { let _ = fs::remove_file(old); }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_file_as_it_was_is_kept_once_an_hour_and_two_of_one_name_apart() {
        let t = tempfile::tempdir().unwrap();
        let (dir, a, b) = (t.path().join("v"), t.path().join("a.ravn"), t.path().join("x").join("a.ravn"));
        keep(&dir, &a).unwrap();
        assert!(all(&dir, &a).is_empty(), "nothing to keep yet");
        fs::write(&a, "one").unwrap();
        keep(&dir, &a).unwrap();
        fs::write(&a, "two").unwrap();
        keep(&dir, &a).unwrap();
        let have = all(&dir, &a);
        assert_eq!((have.len(), fs::read_to_string(&have[0].1).unwrap().as_str()), (1, "one"));
        assert!(all(&dir, &b).is_empty());
    }
}
