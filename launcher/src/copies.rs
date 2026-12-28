//! Copies of every card's saves outside PlayVice's own folder, made by themselves: a card's save-backups are in its
//! folder in data/, so they are gone when that folder is. PlayVice looks at every start and after every game and
//! makes a copy when a card's saves changed since the last one:
//!
//! `<place>/<card>/<time>/7952987A/{saves,storage,settings.ini}`, with playvice-copy.txt beside it (what was copied)
//!
//! The place is `PlayVice saves` in the user's Documents on Windows, `~/.local/share/playvice-saves` on Linux. Of
//! each card the newest few stay, and always the one that is furthest: a game that is begun again never pushes the
//! far save out. The copies count as saves on this PC (App::places): a PlayVice that starts from nothing takes the
//! furthest of them at its first Play.

use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};

use crate::saves;

/// The file that says a folder is a copy PlayVice made: nothing without it is ever deleted here.
const MARK: &str = "playvice-copy.txt";
/// How many of a card's newest copies stay.
const KEEP: usize = 5;

/// Where the copies go. PLAY_SAVE_COPIES names another folder, or `off`.
pub fn place() -> Option<PathBuf> {
    if let Some(named) = std::env::var_os("PLAY_SAVE_COPIES").filter(|v| !v.is_empty()) {
        return (named != "off").then(|| PathBuf::from(named)).filter(|p| p.is_absolute());
    }
    let home = crate::system::home();
    if home.as_os_str().is_empty() {
        return None;
    }
    Some(if cfg!(windows) {
        home.join("Documents").join("PlayVice saves")
    } else {
        std::env::var_os("XDG_DATA_HOME")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| home.join(".local").join("share"))
            .join("playvice-saves")
    })
}

/// What a title folder's saves are, as one number: the names and the bytes of its files.
fn print_of(title: &Path) -> std::io::Result<u64> {
    fn walk(dir: &Path, h: &mut std::collections::hash_map::DefaultHasher) -> std::io::Result<()> {
        let mut entries: Vec<PathBuf> = std::fs::read_dir(dir)?.map(|e| e.map(|e| e.path())).collect::<Result<_, _>>()?;
        entries.sort();
        for p in entries {
            p.file_name().hash(h);
            if p.is_dir() { walk(&p, h)? } else { std::fs::read(&p)?.hash(h) }
        }
        Ok(())
    }
    let mut h = std::collections::hash_map::DefaultHasher::new();
    for part in ["saves", "storage"] {
        let dir = title.join(part);
        if dir.is_dir() {
            part.hash(&mut h);
            walk(&dir, &mut h)?;
        }
    }
    Ok(h.finish())
}

/// The copies of one card, the oldest first.
fn of_card(card: &Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> =
        std::fs::read_dir(card).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.join(MARK).is_file()).collect();
    v.sort();
    v
}

/// The title folders of all copies, each with its card's folder name and its time.
pub fn all(place: &Path) -> Vec<(String, String, PathBuf)> {
    let name = |p: &Path| p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let mut cards: Vec<PathBuf> =
        std::fs::read_dir(place).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect();
    cards.sort();
    cards
        .iter()
        .flat_map(|c| of_card(c).into_iter().rev().map(|p| (name(c), name(&p), p.join(saves::TITLE))).collect::<Vec<_>>())
        .collect()
}

/// Copies one card's saves when they are not what its newest copy holds. True when a copy was made.
fn keep_one(title: &Path, card: &Path, stamp: &str) -> Result<bool, String> {
    let err = |p: &Path, e: std::io::Error| format!("{}: {e}", p.display());
    let print = format!("{:016x}", print_of(title).map_err(|e| err(title, e))?);
    let have = of_card(card);
    let said = |p: &PathBuf| {
        std::fs::read_to_string(p.join(MARK))
            .ok()
            .and_then(|t| t.lines().find_map(|l| l.strip_prefix("print=").map(str::to_string)))
    };
    if have.last().and_then(said).as_deref() == Some(print.as_str()) {
        return Ok(false);
    }
    // written beside its place and moved in whole: a copy that stops halfway is never taken for one
    let (part, dest) = (card.join("copy.part"), card.join(stamp));
    let _ = std::fs::remove_dir_all(&part);
    saves::copy_parts(title, &part.join(saves::TITLE))?;
    std::fs::write(part.join(MARK), format!("A copy of your saves that PlayVice made by itself.\nTo use it: PlayVice, Settings, Saves, IMPORT, and pick this folder.\nprint={print}\n")).map_err(|e| err(&part, e))?;
    std::fs::rename(&part, &dest).map_err(|e| err(&dest, e))?;
    // the newest few stay, and the one that is furthest, whatever its age
    let have = of_card(card);
    let far = saves::furthest(&have.iter().map(|p| p.join(saves::TITLE)).collect::<Vec<_>>());
    for old in &have[..have.len().saturating_sub(KEEP)] {
        if Some(old.join(saves::TITLE)) != far {
            let _ = std::fs::remove_dir_all(old);
        }
    }
    Ok(true)
}

/// Looks at every card of the PlayVice in `root` and copies the saves that changed. Gives how many copies were
/// made; an error names the first that failed, after the others were tried.
pub fn keep(root: &Path, place: &Path) -> Result<usize, String> {
    let (mut made, mut failed) = (0, None);
    let stamp = saves::stamp();
    for e in std::fs::read_dir(root.join("data")).into_iter().flatten().flatten() {
        let folder = e.file_name().to_string_lossy().into_owned();
        let title = saves::title_dir(&e.path());
        if !(folder.starts_with("cnf-") || folder.starts_with("leila")) || saves::mark(&title).is_none() {
            continue;
        }
        match keep_one(&title, &place.join(&folder), &stamp) {
            Ok(true) => made += 1,
            Ok(false) => {}
            Err(e) => failed = failed.or(Some(e)),
        }
    }
    failed.map_or(Ok(made), Err)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(title: &Path, v: u32, bytes: usize) {
        let _ = std::fs::remove_dir_all(title.join("saves"));
        let dir = title.join("saves/0009/guid/Slot15~3").join(format!("v{v}"));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("0"), vec![v as u8; bytes]).unwrap();
    }

    #[test]
    fn a_copy_is_made_when_a_save_changed_and_the_far_one_stays() {
        let dir = std::env::temp_dir().join(format!("playvice-copies-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let (root, place) = (dir.join("PlayVice"), dir.join("copies"));
        let title = saves::title_dir(&root.join("data/cnf-130"));
        // no save, no copy
        std::fs::create_dir_all(&title).unwrap();
        assert_eq!(keep(&root, &place), Ok(0));
        assert!(all(&place).is_empty());
        // a far save is copied once
        write(&title, 200, 450_000);
        assert_eq!(keep(&root, &place), Ok(1));
        assert_eq!(keep(&root, &place), Ok(0));
        let first = all(&place);
        assert_eq!((first.len(), first[0].0.as_str()), (1, "cnf-130"));
        assert_eq!(saves::mark(&first[0].2).unwrap().count, 200);
        // the game is begun again and saved many times: only the newest few stay, and the far one with them
        let card = place.join("cnf-130");
        for n in 1..=9u32 {
            write(&title, 200 + n, 340_000);
            assert_eq!(keep_one(&title, &card, &format!("29990101-00000{n}")), Ok(true));
        }
        // a folder of the player's own in there is left alone
        std::fs::create_dir_all(card.join("00-mine")).unwrap();
        write(&title, 230, 340_000);
        assert_eq!(keep_one(&title, &card, "29990102-000000"), Ok(true));
        let now = all(&place);
        assert_eq!(now.len(), KEEP + 1);
        assert_eq!(now.last().unwrap().2, first[0].2);
        assert!(card.join("00-mine").is_dir());
        // PlayVice's folder is gone: the furthest save is still found, and it goes back in
        std::fs::remove_dir_all(&root).unwrap();
        let far = saves::find(&place).unwrap();
        assert_eq!(far, first[0].2);
        saves::import(&far, &title, &root.join("backups")).unwrap();
        assert_eq!(saves::mark(&title).unwrap().count, 200);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
