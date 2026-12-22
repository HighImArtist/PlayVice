//! One PlayVice at a time. The window's start claims a port on this PC's own address (127.0.0.1, which no other PC
//! reaches), a number that follows from PlayVice's folder. A second start finds the port taken, asks the first to
//! come to the front, and ends. A port that something else holds, or a first one that does not answer as PlayVice
//! of this folder, is no reason not to start: then this start runs without the guard.
//!
//! The first one answers `playvice <mark> ok`, or `playvice <mark> playing` while its window is closed for a game
//! (it opens again when the game ends). One that is about to start itself again (an update, moved files, the
//! window coming back after a game) says nothing, so that its successor waits for the port and takes it.

use std::io::{BufRead, BufReader, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

/// Set by a PlayVice that is about to start itself again: it no longer answers.
static LEAVING: AtomicBool = AtomicBool::new(false);

/// FNV-1a of the folder's path: its mark, and with it the port.
fn mark(root: &Path) -> u32 {
    let mut h: u32 = 0x811c_9dc5;
    for b in root.to_string_lossy().bytes() {
        h = (h ^ b as u32).wrapping_mul(0x0100_0193);
    }
    h
}

fn address(mark: u32) -> SocketAddr {
    SocketAddr::from((Ipv4Addr::LOCALHOST, 47_000 + (mark % 2_000) as u16))
}

pub enum Claim {
    /// This is the one PlayVice of its folder: the port to answer on.
    Mine(TcpListener),
    /// Another one runs and was asked to come to the front; `playing` when its window is closed for a game.
    Other { playing: bool },
    /// The port is held by something that is not PlayVice of this folder: no guard at this start.
    Unknown,
}

/// What the PlayVice that holds the port says, if it is one of this folder.
fn ask(mark: u32) -> Option<bool> {
    let wait = Duration::from_millis(700);
    let mut stream = TcpStream::connect_timeout(&address(mark), wait).ok()?;
    stream.set_read_timeout(Some(wait)).ok()?;
    stream.set_write_timeout(Some(wait)).ok()?;
    stream.write_all(format!("playvice {mark:08x} show\n").as_bytes()).ok()?;
    let mut line = String::new();
    BufReader::new(stream).read_line(&mut line).ok()?;
    match line.trim().strip_prefix(&format!("playvice {mark:08x} "))? {
        "ok" => Some(false),
        "playing" => Some(true),
        _ => None,
    }
}

/// Claims the folder's port, or learns who has it. A holder that does not answer may be a PlayVice that is leaving
/// (its successor is this one): the port is tried again for a few seconds.
pub fn claim(root: &Path) -> Claim {
    let mark = mark(root);
    for _ in 0..20 {
        if let Ok(listener) = TcpListener::bind(address(mark)) {
            return Claim::Mine(listener);
        }
        if let Some(playing) = ask(mark) {
            return Claim::Other { playing };
        }
        std::thread::sleep(Duration::from_millis(150));
    }
    Claim::Unknown
}

/// Answers the starts that come after this one, for as long as the program runs. `show` is called for each (it
/// brings the window to the front) and says whether the window is closed for a game.
pub fn answer(listener: TcpListener, root: &Path, show: impl Fn() -> bool + Send + 'static) {
    let mark = mark(root);
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            if LEAVING.load(Ordering::SeqCst) {
                continue;
            }
            let _ = stream.set_read_timeout(Some(Duration::from_millis(700)));
            let mut line = String::new();
            let read = stream.try_clone().map(BufReader::new).and_then(|mut r| r.read_line(&mut line));
            if read.is_ok() && line.trim() == format!("playvice {mark:08x} show") {
                let playing = show();
                let _ = stream.write_all(format!("playvice {mark:08x} {}\n", if playing { "playing" } else { "ok" }).as_bytes());
            }
        }
    });
}

/// This PlayVice is about to start itself again and end: it stops answering, so the new one takes the port.
pub fn leave() {
    LEAVING.store(true, Ordering::SeqCst);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::sync::atomic::AtomicUsize;

    #[test]
    fn a_second_start_finds_the_first_and_asks_it_to_show() {
        let root = std::env::temp_dir().join(format!("playvice-single-{}", std::process::id()));
        let Claim::Mine(listener) = claim(&root) else { panic!("the port of a folder nobody uses is free") };
        let (asked, playing) = (Arc::new(AtomicUsize::new(0)), Arc::new(AtomicBool::new(false)));
        let (a, p) = (asked.clone(), playing.clone());
        answer(listener, &root, move || {
            a.fetch_add(1, Ordering::SeqCst);
            p.load(Ordering::SeqCst)
        });
        // a second start: the first is asked to show, and says whether it is closed for a game
        assert!(matches!(claim(&root), Claim::Other { playing: false }));
        playing.store(true, Ordering::SeqCst);
        assert!(matches!(claim(&root), Claim::Other { playing: true }));
        assert_eq!(asked.load(Ordering::SeqCst), 2);
        // a PlayVice that is leaving answers nothing: its successor waits for the port, then starts without the guard
        leave();
        assert!(matches!(claim(&root), Claim::Unknown));
        LEAVING.store(false, Ordering::SeqCst);
        // another folder has another mark
        assert_ne!(mark(&root), mark(&root.join("x")));
    }
}
