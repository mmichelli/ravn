//! Downloading the models.  A download that breaks goes on where it was, now or the next time;
//! a file gets its name only when its checksum is right.

use ravn_core::{engine::Why, models::{beside, missing, File}};
use sha2::{Digest, Sha256};
use std::{fs, io::{ErrorKind, Read, Write}, path::Path, time::Duration};

const TRIES: u32 = 5;

pub fn get(dir: &Path, languages: &[String], tell: impl FnMut(u64, u64)) -> Result<(), Why> { all(dir, &missing(dir, languages), tell) }

/// Put the models that are on this computer already in their place.  Opens no connection.
pub fn take(dir: &Path, languages: &[String]) { if let Some(near) = beside(dir) { for f in missing(dir, languages) { have(&near, dir, f); } } }

fn have(near: &Path, dir: &Path, f: &File) -> bool {
    let (theirs, to) = (near.join(f.path), dir.join(f.path));
    if !fs::metadata(&theirs).is_ok_and(|m| m.len() == f.size) || !sum(&theirs).is_ok_and(|s| f.is(&s)) { return false }
    let _ = fs::create_dir_all(to.parent().expect("in a folder"));
    let _ = fs::remove_file(&to);
    // Two names for one file take the room of one.
    fs::hard_link(&theirs, &to).is_ok() || fs::copy(&theirs, &to).is_ok()
}

fn all(dir: &Path, files: &[&File], mut tell: impl FnMut(u64, u64)) -> Result<(), Why> {
    let whole = files.iter().map(|f| f.size).sum();
    let mut done = 0;
    tell(0, whole);
    let near = beside(dir);
    for f in files {
        let to = dir.join(f.path);
        fs::create_dir_all(to.parent().expect("in a folder")).map_err(disk)?;
        if !near.as_ref().is_some_and(|n| have(n, dir, f)) { fetch(f, &to, |n| tell(done + n, whole))? }
        done += f.size;
        tell(done, whole);
    }
    Ok(())
}

fn disk(e: std::io::Error) -> Why { if matches!(e.kind(), ErrorKind::StorageFull | ErrorKind::QuotaExceeded) { Why::Full } else { Why::Unreadable } }

fn sum(path: &Path) -> std::io::Result<String> {
    let (mut file, mut hash, mut part) = (fs::File::open(path)?, Sha256::new(), vec![0; 1 << 20]);
    loop {
        let n = file.read(&mut part)?;
        if n == 0 { return Ok(hash.finalize().iter().map(|b| format!("{b:02x}")).collect()) }
        hash.update(&part[..n]);
    }
}

fn fetch(f: &File, to: &Path, mut tell: impl FnMut(u64)) -> Result<(), Why> {
    let part = to.with_extension("part");
    let web: ureq::Agent = ureq::Agent::config_builder().timeout_connect(Some(Duration::from_secs(20))).timeout_recv_response(Some(Duration::from_secs(60))).user_agent("Ravn").build().into();
    for attempt in 0..TRIES {
        if attempt > 0 { std::thread::sleep(Duration::from_secs(u64::from(attempt) * 2)) }
        let mut have = fs::metadata(&part).map_or(0, |m| m.len());
        if have > f.size { let _ = fs::remove_file(&part); have = 0 }
        if have < f.size {
            let Ok(answer) = web.get(f.from).header("Range", format!("bytes={have}-")).call() else { continue };
            // A server that starts from the beginning is taken at its word.
            let on = answer.status() == 206;
            let mut file = fs::OpenOptions::new().create(true).append(on).write(true).truncate(!on).open(&part).map_err(disk)?;
            if !on { have = 0 }
            let (mut body, mut some) = (answer.into_body().into_reader(), vec![0; 1 << 17]);
            // No more than it should be, whoever sends it.
            while have < f.size {
                match body.read(&mut some) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => { file.write_all(&some[..n]).map_err(disk)?; have += n as u64; tell(have.min(f.size)) }
                }
            }
            file.sync_all().map_err(disk)?;
        }
        if have < f.size { continue }
        if sum(&part).map_err(disk)? == f.sha256 { return fs::rename(&part, to).map_err(disk) }
        let _ = fs::remove_file(&part);
    }
    Err(Why::Offline)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{io::{BufRead, BufReader}, net::TcpListener};

    /// A server that breaks off every answer after `most` bytes, and says what was asked of it.
    fn server(text: &'static [u8], most: usize) -> (String, std::sync::mpsc::Receiver<usize>) {
        let door = TcpListener::bind("127.0.0.1:0").unwrap();
        let (tell, told) = std::sync::mpsc::channel();
        let at = format!("http://{}/f", door.local_addr().unwrap());
        std::thread::spawn(move || for guest in door.incoming() {
            let mut guest = guest.unwrap();
            let from = BufReader::new(guest.try_clone().unwrap()).lines().map_while(Result::ok).take_while(|l| !l.is_empty()).filter_map(|l| l.to_lowercase().strip_prefix("range: bytes=").map(|r| r.trim_end_matches('-').parse::<usize>().unwrap())).last().unwrap();
            let _ = tell.send(from);
            let rest = &text[from..];
            let _ = write!(guest, "HTTP/1.1 206 Partial Content\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", rest.len());
            let _ = guest.write_all(&rest[..rest.len().min(most)]);
        });
        (at, told)
    }
    fn model(from: String, sha256: &str) -> File { File { path: "m/a.onnx", from: from.leak(), size: 10, sha256: sha256.to_string().leak() } }
    const TEN: &str = "84d89877f0d4041efb6bf91a16f0248f2fd573e6af05c19f96bedb9f882f7882";

    #[test]
    fn a_broken_download_goes_on_where_it_was() {
        let dir = tempfile::tempdir().unwrap();
        let (at, told) = server(b"0123456789", 6);
        let mut seen = Vec::new();
        all(dir.path(), &[&model(at, TEN)], |n, of| seen.push((n, of))).unwrap();
        assert_eq!(fs::read(dir.path().join("m/a.onnx")).unwrap(), b"0123456789");
        assert_eq!(told.try_iter().collect::<Vec<_>>(), [0, 6]);
        assert!(seen.first() == Some(&(0, 10)) && seen.last() == Some(&(10, 10)) && seen.is_sorted());
        assert!(!dir.path().join("m/a.part").exists());
    }

    #[test]
    fn what_elg_has_is_not_downloaded() {
        let data = tempfile::tempdir().unwrap();
        let (elg, ours) = (data.path().join("elg/models/m"), data.path().join("ravn/models"));
        fs::create_dir_all(&elg).unwrap();
        fs::write(elg.join("a.onnx"), "0123456789").unwrap();
        let ten = model("http://127.0.0.1:1/".into(), TEN);
        assert!(!have(&elg, &ours, &model("http://127.0.0.1:1/".into(), "another")), "of the right size, and something else");
        all(&ours, &[&ten], |_, _| {}).unwrap();
        assert_eq!(fs::read(ours.join("m/a.onnx")).unwrap(), b"0123456789");
    }
}
