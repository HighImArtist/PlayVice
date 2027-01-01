//! What follows a player from build to build, so that an update is one Play: the newest save on this PC and the
//! pipelines of the build of the same line that was played last. PlayVice looks for both by itself, in its own
//! cards' folders and in the LarpCity and Leila folders it finds on the PC (installs.rs).
//!
//! - Saves: a build that has no save starts with the one on this PC that is furthest (saves.rs, `Mark`): the
//!   biggest save number, and of equal numbers the largest saves folder; a clearly smaller folder never wins. A build that has one is asked about at
//!   Play (`Mode::Ask`), follows without a word (`Always`) or is left alone (`Never`): save_follow= in
//!   data/play.cfg. What a build had goes to its save-backups folder first, and those folders and copies put in
//!   PlayVice's folder by hand are looked at too: a larger save in one is asked about, never taken unasked.
//! - Pipelines: a build without a cache gets a copy of the cache of the build of its line (LarpCity's or Leila's)
//!   whose pipelines were written last. larp keys what it caches, so a build makes again only what does not fit.
//!
//! Nothing here writes into an install of the player's own: those are only read.

use std::path::{Path, PathBuf};
use std::time::SystemTime;

use crate::saves::{self, Mark};

/// Whose engine a build is: LarpCity's or a fork's. Saves go between them, pipelines do not.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Line {
    Larp,
    Leila,
    Vodka,
    VodkaC,
    Suspect,
}

impl Line {
    /// The line of a card or of a folder in data/.
    pub fn of(id: &str) -> Line {
        if id.starts_with("leila") || id.starts_with("own-leila") {
            Line::Leila
        } else if id.starts_with("cnf-vodkac") {
            Line::VodkaC
        } else if id.starts_with("cnf-suspect") {
            Line::Suspect
        } else if id.starts_with("cnf-vodka") {
            Line::Vodka
        } else {
            Line::Larp
        }
    }
}

/// A place on this PC where a build keeps what it writes: `data` and `cache` are in `root`, its saves in `title`.
/// One that is `kept` is no build's: saves an import put in save-backups, or a copy somebody put in a folder.
#[derive(Clone, Debug, PartialEq)]
pub struct Place {
    pub name: String,
    pub root: PathBuf,
    pub line: Line,
    pub title: PathBuf,
    pub kept: bool,
}

impl Place {
    /// A build's place.
    pub fn build(name: String, root: PathBuf, line: Line) -> Place {
        Place { name, title: saves::title_dir(&root), root, line, kept: false }
    }

    /// Saves that are no build's, in the title folder `title`.
    pub fn kept(name: String, title: PathBuf) -> Place {
        Place { name, root: title.clone(), title, line: Line::Larp, kept: true }
    }
}

/// What Play does when another build on this PC has a save that is further than the chosen build's.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Mode {
    Ask,
    /// One save for every card: the furthest comes along at Play (what a card had goes to its backups first).
    #[default]
    Always,
    Never,
}

impl Mode {
    pub const ALL: [Mode; 3] = [Mode::Ask, Mode::Always, Mode::Never];

    pub fn load(value: Option<&str>) -> Mode {
        Mode::ALL.into_iter().find(|m| Some(m.key()) == value).unwrap_or_default()
    }

    pub fn key(self) -> &'static str {
        match self {
            Mode::Ask => "ask",
            Mode::Always => "always",
            Mode::Never => "never",
        }
    }
}

/// Whether a place's save is ahead of a build's. Another build's is when it is further (saves.rs, `further`). One
/// that was kept or copied only when it is clearly the larger: an import that put a save with a lower number in
/// its place was the player's own choice, and is not asked about again.
pub fn ahead(place: &Place, theirs: &Mark, mine: Option<&Mark>) -> bool {
    if place.kept { mine.is_none_or(|m| saves::smaller(m, theirs)) } else { saves::further(theirs, mine) }
}

/// Whether a save may take a build's place without a question: the build has none, or the save is another
/// build's and has the higher number too. A save that was kept or copied, and one that is larger under a lower
/// number, is asked about first, also by `Mode::Always`: a game that was begun again on purpose stays.
pub fn unasked(place: &Place, theirs: &Mark, mine: Option<&Mark>) -> bool {
    mine.is_none_or(|m| !place.kept && theirs.count > m.count)
}

/// The place, other than the build's own, whose save is the furthest and ahead of the build's: of the ones about
/// as large as the largest, a build's before one that was kept, then the biggest number, then the largest folder.
/// `quiet` leaves out what is asked about first.
pub fn newest<'a>(places: &'a [Place], own: &Path, mine: Option<&Mark>, quiet: bool) -> Option<(&'a Place, Mark)> {
    let all: Vec<(&Place, Mark)> = places
        .iter()
        .filter(|p| p.root != own)
        .filter_map(|p| Some((p, saves::mark(&p.title)?)))
        .filter(|(p, m)| ahead(p, m, mine) && (!quiet || unasked(p, m, mine)))
        .collect();
    let largest = all.iter().map(|(_, m)| *m).max_by_key(|m| m.bytes)?;
    // of equals the first: the list is turned so that `max_by_key`, which gives the last, gives that one
    all.into_iter().rev().filter(|(_, m)| !saves::smaller(m, &largest)).max_by_key(|(p, m)| (!p.kept, m.rank()))
}

/// The one save of this PC: the furthest of every place's, by the rule `newest` goes by (of the ones about as large
/// as the largest a build's before one that was kept, then the biggest number, then the largest folder).
pub fn furthest(places: &[Place]) -> Option<(&Place, Mark)> {
    let all: Vec<(&Place, Mark)> = places.iter().filter_map(|p| Some((p, saves::mark(&p.title)?))).collect();
    let largest = all.iter().map(|(_, m)| *m).max_by_key(|m| m.bytes)?;
    all.into_iter().rev().filter(|(_, m)| !saves::smaller(m, &largest)).max_by_key(|(p, m)| (!p.kept, m.rank()))
}

/// When a cache's pipelines were last written: the newest of the files in its `pipelines` folder.
fn written(cache: &Path) -> Option<SystemTime> {
    std::fs::read_dir(cache.join("pipelines"))
        .ok()?
        .flatten()
        .filter_map(|e| e.metadata().ok())
        .filter(|m| m.is_file())
        .filter_map(|m| m.modified().ok())
        .max()
}

/// The place of a line, other than the build's own, whose pipelines were written last.
pub fn pipelines_from<'a>(places: &'a [Place], own: &Path, line: Line) -> Option<&'a Place> {
    places
        .iter()
        .filter(|p| !p.kept && p.line == line && p.root != own)
        .filter_map(|p| Some((written(&p.root.join("cache"))?, p)))
        .max_by_key(|(at, _)| *at)
        .map(|(_, p)| p)
}

/// Whether a build has a cache already: a folder with something in it.
pub fn has_cache(root: &Path) -> bool {
    std::fs::read_dir(root.join("cache")).is_ok_and(|mut d| d.next().is_some())
}

/// The bytes of a folder's files.
pub fn size(dir: &Path) -> u64 {
    let Ok(entries) = std::fs::read_dir(dir) else { return 0 };
    entries.flatten().map(|e| if e.path().is_dir() { size(&e.path()) } else { e.metadata().map(|m| m.len()).unwrap_or(0) }).sum()
}

/// A build's first cache as a copy of another's: written beside its place and moved in whole, so that a copy that
/// stops halfway leaves nothing. `stop` is asked between files; false when it stopped the copy.
pub fn copy_cache(from: &Path, root: &Path, stop: &dyn Fn() -> bool) -> std::io::Result<bool> {
    fn copy(from: &Path, to: &Path, stop: &dyn Fn() -> bool) -> std::io::Result<bool> {
        std::fs::create_dir_all(to)?;
        for e in std::fs::read_dir(from)? {
            let e = e?;
            let (a, b) = (e.path(), to.join(e.file_name()));
            if a.is_dir() {
                if !copy(&a, &b, stop)? {
                    return Ok(false);
                }
            } else {
                if stop() {
                    return Ok(false);
                }
                std::fs::copy(&a, &b)?;
            }
        }
        Ok(true)
    }
    let part = root.join("cache.part");
    let _ = std::fs::remove_dir_all(&part);
    std::fs::create_dir_all(root)?;
    let done = copy(from, &part, stop)
        .and_then(|done| if done { std::fs::rename(&part, root.join("cache")).map(|_| true) } else { Ok(false) });
    if !matches!(done, Ok(true)) {
        let _ = std::fs::remove_dir_all(&part);
    }
    done
}

#[cfg(test)]
mod tests {
    use super::*;

    fn save(root: &Path, v: u32) {
        save_of(&saves::title_dir(root), v, 100_000);
    }

    fn save_of(title: &Path, v: u32, bytes: usize) {
        let dir = title.join("saves/0009/guid/Slot15~3").join(format!("v{v}"));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("0"), vec![7u8; bytes]).unwrap();
    }

    #[test]
    fn the_larger_save_wins_and_what_was_kept_is_asked_about() {
        let root = std::env::temp_dir().join(format!("playvice-follow-size-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let build = |name: &str| Place::build(name.to_string(), root.join(name), Line::Larp);
        let backup = Place::kept("backup".to_string(), root.join("played/save-backups/20261212-022833"));
        let places = [build("begun"), build("played"), build("far"), build("new"), backup.clone()];
        // a game begun again under a high number, two that are far, and a far one an import kept
        save_of(&places[0].title, 1300, 340_000);
        save_of(&places[1].title, 849, 430_000);
        save_of(&places[2].title, 1242, 470_000);
        save_of(&backup.title, 1266, 450_000);
        let mark = |i: usize| saves::mark(&places[i].title);
        // a build without a save takes the highest number of the large ones, a build's before one that was kept
        assert_eq!(newest(&places, &places[3].root, None, false).unwrap().0.name, "far");
        assert_eq!(newest(&places, &places[3].root, None, true).unwrap().0.name, "far");
        assert_eq!(newest(&places[3..], &places[3].root, None, true).unwrap().0.name, "backup");
        // the game begun again is behind them, but none comes without a question: its number is the highest
        let mine = mark(0);
        assert_eq!(newest(&places, &places[0].root, mine.as_ref(), false).unwrap().0.name, "far");
        assert!(newest(&places, &places[0].root, mine.as_ref(), true).is_none());
        let only = [places[0].clone(), backup.clone()];
        assert_eq!(newest(&only, &only[0].root, mine.as_ref(), false).unwrap().0.name, "backup");
        assert!(newest(&only, &only[0].root, mine.as_ref(), true).is_none());
        // a build that is far: another build's higher number comes by itself, the small save never
        let mine = mark(1);
        assert_eq!(newest(&places, &places[1].root, mine.as_ref(), true).unwrap().0.name, "far");
        // a kept save about as large is not ahead, whatever its number: putting an older one there was a choice
        let mine = mark(2);
        assert_eq!(newest(&places, &places[2].root, mine.as_ref(), false), None);
        // what was kept gives no pipelines
        std::fs::create_dir_all(backup.root.join("cache/pipelines")).unwrap();
        std::fs::write(backup.root.join("cache/pipelines/a.bin"), "x").unwrap();
        assert!(pipelines_from(&places, &places[3].root, Line::Larp).is_none());
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn the_furthest_save_and_the_last_played_pipelines_are_found() {
        let root = std::env::temp_dir().join(format!("playvice-follow-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let place = |name: &str, line| Place::build(name.to_string(), root.join(name), line);
        let places =
            [place("cnf-130", Line::Larp), place("cnf-rc", Line::Larp), place("leila", Line::Leila), place("new", Line::Larp)];
        save(&places[0].root, 840);
        save(&places[1].root, 1228);
        save(&places[2].root, 900);
        // saves: the furthest of the others, whatever its line; none when the build's own is the furthest
        let mine = saves::mark(&saves::title_dir(&places[0].root));
        assert_eq!(newest(&places, &places[0].root, mine.as_ref(), false).unwrap().0.name, "cnf-rc");
        assert_eq!(newest(&places, &places[3].root, None, false).unwrap().0.name, "cnf-rc");
        let mine = saves::mark(&saves::title_dir(&places[1].root));
        assert!(newest(&places, &places[1].root, mine.as_ref(), false).is_none());
        // pipelines: of the build's own line only, the ones written last
        for (i, name) in ["cnf-130", "leila", "cnf-rc"].iter().enumerate() {
            let dir = root.join(name).join("cache/pipelines");
            std::fs::create_dir_all(dir.join("blobs")).unwrap();
            let file = std::fs::File::create(dir.join("created-pipelines.bin")).unwrap();
            file.set_modified(SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1_000_000 * (i as u64 + 1))).unwrap();
            std::fs::write(dir.join("blobs/a.bin"), name).unwrap();
        }
        assert_eq!(pipelines_from(&places, &places[3].root, Line::Larp).unwrap().name, "cnf-rc");
        assert_eq!(pipelines_from(&places, &places[1].root, Line::Larp).unwrap().name, "cnf-130");
        assert_eq!(pipelines_from(&places, &places[3].root, Line::Leila).unwrap().name, "leila");
        assert!(pipelines_from(&places, &places[2].root, Line::Leila).is_none());
        // the copy: whole, or not at all
        assert!(!has_cache(&places[3].root));
        assert!(!copy_cache(&places[1].root.join("cache"), &places[3].root, &|| true).unwrap());
        assert!(!has_cache(&places[3].root) && !places[3].root.join("cache.part").exists());
        assert!(copy_cache(&places[1].root.join("cache"), &places[3].root, &|| false).unwrap());
        assert_eq!(std::fs::read_to_string(places[3].root.join("cache/pipelines/blobs/a.bin")).unwrap(), "cnf-rc");
        assert!(has_cache(&places[3].root) && size(&places[3].root.join("cache")) == 6);
        assert_eq!(Mode::load(Some("always")), Mode::Always);
        assert_eq!(Mode::load(None), Mode::Always);
        std::fs::remove_dir_all(&root).unwrap();
    }
}
