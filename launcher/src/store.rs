//! Where PlayVice keeps its files, and moving them to another drive.
//!
//! PlayVice's folder holds what it builds and what the games write: layers/ (the game programs), data/ (saves,
//! settings, caches, logs, on Linux the Proton prefixes), nvidia/, scripts/, the link to the repository and, when
//! PlayVice is on another drive than the system's, play-build/ (what the builds download and compile). It is
//! beside the program, or in the user's own folder (%LOCALAPPDATA%\PlayVice, ~/.local/share/PlayVice). A player
//! whose drive is full can put it anywhere: the files are moved, and a one-line file `root.txt` in the first
//! place names the new one, which is how the next start finds it.
//!
//! A move is done in this order, so that no step can lose anything: everything is put in the new place (a rename
//! on the same drive; else a copy that is counted and compared), then root.txt is written, and only then are the
//! copied originals removed. A failure before the end leaves the old place as it was.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

/// What of a PlayVice folder is PlayVice's own and moves with it. Not the program, and not what a package has
/// beside it.
pub const ITEMS: [&str; 7] = ["layers", "data", "nvidia", "scripts", "source", "source.txt", "play-build"];
/// The file in the first place that names the folder in use.
pub const POINTER: &str = "root.txt";

/// The folder root.txt in `base` names, and whether it is there. None without such a file.
pub fn pointed(base: &Path) -> Option<(PathBuf, bool)> {
    let text = std::fs::read_to_string(base.join(POINTER)).ok()?;
    let dir = PathBuf::from(text.lines().next()?.trim());
    (dir.is_absolute() && dir != base).then(|| {
        let there = dir.is_dir();
        (dir, there)
    })
}

/// The folder a player picked, as PlayVice uses it: a folder PlayVice in it, or the folder itself when it is
/// named so already.
pub fn dest_in(picked: &Path) -> PathBuf {
    if picked.file_name().is_some_and(|n| n.eq_ignore_ascii_case("PlayVice")) {
        picked.to_path_buf()
    } else {
        picked.join("PlayVice")
    }
}

/// What a tree holds: its files and links, and the bytes of its files. Links are counted, not followed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sum {
    pub entries: u64,
    pub bytes: u64,
}

fn measure_into(path: &Path, sum: &mut Sum) -> std::io::Result<()> {
    let meta = std::fs::symlink_metadata(path)?;
    if meta.file_type().is_symlink() {
        sum.entries += 1;
    } else if meta.is_dir() {
        for e in std::fs::read_dir(path)? {
            measure_into(&e?.path(), sum)?;
        }
    } else if meta.is_file() {
        sum.entries += 1;
        sum.bytes += meta.len();
    }
    Ok(())
}

pub fn measure(path: &Path) -> std::io::Result<Sum> {
    let mut sum = Sum::default();
    measure_into(path, &mut sum)?;
    Ok(sum)
}

/// PlayVice's own files in a folder, all together. What cannot be read counts as nothing.
pub fn size(root: &Path) -> Sum {
    let mut sum = Sum::default();
    for item in ITEMS {
        let _ = measure_into(&root.join(item), &mut sum);
    }
    sum
}

fn exists(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_ok()
}

#[cfg(unix)]
fn link(target: &Path, at: &Path) -> std::io::Result<()> {
    std::os::unix::fs::symlink(target, at)
}
#[cfg(not(unix))]
fn link(_target: &Path, at: &Path) -> std::io::Result<()> {
    // a link in PlayVice's files on Windows is not something PlayVice made: left alone, and the move stops
    Err(std::io::Error::other(format!("{} is a link, which PlayVice does not move", at.display())))
}

/// A copy of a tree: files with their times and rights, links as links. `done` counts the bytes written.
fn copy_tree(from: &Path, to: &Path, done: &AtomicU64) -> std::io::Result<()> {
    let meta = std::fs::symlink_metadata(from)?;
    if meta.file_type().is_symlink() {
        link(&std::fs::read_link(from)?, to)
    } else if meta.is_dir() {
        std::fs::create_dir_all(to)?;
        for e in std::fs::read_dir(from)? {
            let e = e?;
            copy_tree(&e.path(), &to.join(e.file_name()), done)?;
        }
        #[cfg(unix)]
        std::fs::set_permissions(to, meta.permissions())?;
        Ok(())
    } else if meta.is_file() {
        let n = std::fs::copy(from, to)?;
        done.fetch_add(n, Ordering::Relaxed);
        // the time it was written: the newest save and the newest log stay the newest
        if let (Ok(t), Ok(f)) = (meta.modified(), std::fs::OpenOptions::new().append(true).open(to)) {
            let _ = f.set_modified(t);
        }
        Ok(())
    } else {
        // a socket or a pipe a program left behind: nothing to take along
        Ok(())
    }
}

/// A tree away. Windows refuses a file marked read-only: those marks are taken off and it is tried once more.
pub fn remove_tree(path: &Path) -> std::io::Result<()> {
    let meta = std::fs::symlink_metadata(path)?;
    if !meta.is_dir() {
        return std::fs::remove_file(path);
    }
    let first = std::fs::remove_dir_all(path);
    #[cfg(windows)]
    if first.is_err() {
        fn writable(path: &Path) {
            let Ok(meta) = std::fs::symlink_metadata(path) else { return };
            let mut rights = meta.permissions();
            if rights.readonly() {
                #[allow(clippy::permissions_set_readonly_false)]
                rights.set_readonly(false);
                let _ = std::fs::set_permissions(path, rights);
            }
            if meta.is_dir() {
                for e in std::fs::read_dir(path).into_iter().flatten().flatten() {
                    writable(&e.path());
                }
            }
        }
        writable(path);
        return std::fs::remove_dir_all(path);
    }
    first
}

fn err(what: &str, path: &Path, e: std::io::Error) -> String {
    format!("{what} {}: {e}", path.display())
}

/// Whether PlayVice's files can go from `root` to `dest`; else why not, in words for the player. `free` gives the
/// free bytes of the drive a folder is on. The folder `dest` is made.
pub fn check(root: &Path, dest: &Path, linux: bool, free: &dyn Fn(&Path) -> Option<u64>) -> Result<(), String> {
    if !dest.is_absolute() {
        return Err("Pick a folder by its full path.".into());
    }
    if dest == root {
        return Err("PlayVice's files are in that folder already.".into());
    }
    if ITEMS.iter().any(|item| dest.starts_with(root.join(item))) {
        return Err("That folder is inside PlayVice's own files. Pick one outside them.".into());
    }
    if let Some(item) = ITEMS.iter().find(|item| exists(&dest.join(item))) {
        return Err(format!(
            "{} already has a folder or file \"{item}\": PlayVice does not mix its files with what is there. Pick an empty folder.",
            dest.display()
        ));
    }
    std::fs::create_dir_all(dest).map_err(|e| err("PlayVice cannot make", dest, e))?;
    let probe = dest.join("playvice-write-test.tmp");
    std::fs::write(&probe, b"x").map_err(|e| err("PlayVice cannot write in", dest, e))?;
    let _ = std::fs::remove_file(&probe);
    if linux {
        // a Proton prefix is made of links and programs: a drive that keeps neither (FAT, exFAT, some NTFS mounts)
        // cannot hold a game's files
        let at = dest.join("playvice-link-test.tmp");
        let _ = std::fs::remove_file(&at);
        let linked = link(Path::new("playvice-write-test.tmp"), &at);
        let _ = std::fs::remove_file(&at);
        if linked.is_err() {
            return Err(format!(
                "{} is on a drive that keeps no links (a Windows-formatted one?). The games' files need them: pick a folder on a Linux drive (ext4, btrfs, xfs).",
                dest.display()
            ));
        }
    }
    // another drive needs the room for a copy; on the same one a rename takes none
    let same = {
        let (a, b) = (root.join("playvice-move-test.tmp"), dest.join("playvice-move-test.tmp"));
        let same = std::fs::write(&a, b"x").is_ok() && std::fs::rename(&a, &b).is_ok();
        let _ = std::fs::remove_file(&a);
        let _ = std::fs::remove_file(&b);
        same
    };
    if !same {
        let need = size(root).bytes;
        if let Some(have) = free(dest)
            && have < need + (1 << 30)
        {
            let gib = |b: u64| format!("{:.1} GB", b as f64 / (1u64 << 30) as f64);
            return Err(format!(
                "Not enough room there: PlayVice's files are {}, and that drive has {} free.",
                gib(need),
                gib(have)
            ));
        }
    }
    Ok(())
}

/// Moves PlayVice's own files from `root` to `dest` (see the module's words for the order), and writes or takes
/// away root.txt in `base`, the first place. `done` counts the bytes copied. Gives a note for the player when the
/// move worked but something of the old place could not be removed.
pub fn move_all(base: &Path, root: &Path, dest: &Path, done: &AtomicU64) -> Result<Option<String>, String> {
    std::fs::create_dir_all(dest).map_err(|e| err("PlayVice cannot make", dest, e))?;
    let mut renamed: Vec<&str> = Vec::new();
    let mut copied: Vec<&str> = Vec::new();
    let part = |item: &str| dest.join(format!("{item}.part"));
    let mut put = || -> Result<(), String> {
        for item in ITEMS {
            let (from, to) = (root.join(item), dest.join(item));
            if !exists(&from) {
                continue;
            }
            if std::fs::rename(&from, &to).is_ok() {
                renamed.push(item);
                continue;
            }
            // another drive: a copy under another name (what a move that was cut short left is cleared first),
            // compared with the original
            let part = part(item);
            if exists(&part) {
                remove_tree(&part).map_err(|e| err("could not clear", &part, e))?;
            }
            copied.push(item);
            copy_tree(&from, &part, done).map_err(|e| err("copying", &from, e))?;
            let (a, b) =
                (measure(&from).map_err(|e| err("reading", &from, e))?, measure(&part).map_err(|e| err("reading", &part, e))?);
            if a != b {
                return Err(format!(
                    "the copy of {} is not the same as the original ({} files and {} bytes against {} and {})",
                    from.display(),
                    b.entries,
                    b.bytes,
                    a.entries,
                    a.bytes
                ));
            }
        }
        // every copy is whole: they take their names
        for item in &copied {
            std::fs::rename(part(item), dest.join(item)).map_err(|e| err("could not finish", &dest.join(item), e))?;
        }
        Ok(())
    };
    let pointer = base.join(POINTER);
    let named = put().and_then(|_| {
        if dest == base {
            match std::fs::remove_file(&pointer) {
                Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(err("could not remove", &pointer, e)),
                _ => Ok(()),
            }
        } else {
            std::fs::create_dir_all(base)
                .and_then(|_| std::fs::write(&pointer, format!("{}\n", dest.display())))
                .map_err(|e| err("could not write", &pointer, e))
        }
    });
    if let Err(e) = named {
        // back to how it was: what was renamed goes back, what was copied is removed (its original never left)
        for item in &renamed {
            let _ = std::fs::rename(dest.join(item), root.join(item));
        }
        for item in &copied {
            let _ = remove_tree(&part(item));
            let _ = remove_tree(&dest.join(item));
        }
        return Err(e);
    }
    // the new place is in use from the next start: the originals of what was copied can go
    let left: Vec<String> = copied
        .iter()
        .filter(|item| remove_tree(&root.join(item)).is_err())
        .map(|item| root.join(item).display().to_string())
        .collect();
    Ok((!left.is_empty())
        .then(|| format!("Some of the old files could not be removed and are yours to delete: {}", left.join(", "))))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("playvice-store-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn file(path: PathBuf, text: &str) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    fn filled(name: &str) -> PathBuf {
        let root = temp(name);
        file(root.join("data").join("play.cfg"), "game_dir=/g\n");
        file(
            root.join("data").join("cnf-130").join("data").join("7952987A").join("saves").join("slot1").join("save.bin"),
            "a save",
        );
        file(root.join("layers").join("cnf-130").join("bin").join("larp.exe"), "program");
        file(root.join("PlayVice.exe"), "the program itself");
        #[cfg(unix)]
        std::os::unix::fs::symlink("/somewhere/else", root.join("source")).unwrap();
        root
    }

    #[test]
    fn a_move_takes_everything_of_playvice_and_names_the_new_place() {
        let root = filled("from");
        let dest = dest_in(&temp("to"));
        let before = size(&root);
        assert!(before.entries >= 3 && before.bytes > 0);
        check(&root, &dest, cfg!(unix), &|_| Some(u64::MAX)).unwrap();
        let done = AtomicU64::new(0);
        assert_eq!(move_all(&root, &root, &dest, &done), Ok(None));
        // all of it is in the new place, nothing of it in the old one, and the program stayed
        assert_eq!(size(&dest), before);
        assert_eq!(size(&root), Sum::default());
        assert_eq!(
            std::fs::read_to_string(
                dest.join("data").join("cnf-130").join("data").join("7952987A").join("saves").join("slot1").join("save.bin")
            )
            .unwrap(),
            "a save"
        );
        assert!(root.join("PlayVice.exe").is_file() && !dest.join("PlayVice.exe").exists());
        #[cfg(unix)]
        assert_eq!(std::fs::read_link(dest.join("source")).unwrap(), PathBuf::from("/somewhere/else"));
        // the first place names it
        assert_eq!(pointed(&root), Some((dest.clone(), true)));
        // and back: the files return and the name is gone
        check(&dest, &root, cfg!(unix), &|_| Some(u64::MAX)).unwrap();
        assert_eq!(move_all(&root, &dest, &root, &done), Ok(None));
        assert_eq!(size(&root), before);
        assert_eq!(pointed(&root), None);
        for d in [&root, dest.parent().unwrap()] {
            let _ = std::fs::remove_dir_all(d);
        }
    }

    #[test]
    fn a_copy_to_another_drive_is_whole_and_keeps_links_and_times() {
        let root = filled("copy");
        let to = temp("copied").join("data");
        let done = AtomicU64::new(0);
        let old = std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1_700_000_000);
        let save = root.join("data").join("cnf-130").join("data").join("7952987A").join("saves").join("slot1").join("save.bin");
        std::fs::OpenOptions::new().append(true).open(&save).unwrap().set_modified(old).unwrap();
        copy_tree(&root.join("data"), &to, &done).unwrap();
        assert_eq!(measure(&to).unwrap(), measure(&root.join("data")).unwrap());
        assert_eq!(done.load(Ordering::Relaxed), measure(&to).unwrap().bytes);
        let copied = to.join("cnf-130").join("data").join("7952987A").join("saves").join("slot1").join("save.bin");
        assert_eq!(std::fs::metadata(copied).unwrap().modified().unwrap(), old);
        #[cfg(unix)]
        {
            let at = temp("copied-link").join("source");
            copy_tree(&root.join("source"), &at, &done).unwrap();
            assert_eq!(std::fs::read_link(&at).unwrap(), PathBuf::from("/somewhere/else"));
            let _ = std::fs::remove_dir_all(at.parent().unwrap());
        }
        remove_tree(&to).unwrap();
        assert!(!to.exists());
        for d in [&root, to.parent().unwrap()] {
            let _ = std::fs::remove_dir_all(d);
        }
    }

    /// The same across two drives (Linux: the temporary folder and /dev/shm are two file systems on most PCs), where
    /// a rename cannot do it: copied, compared, and only then removed from the old place.
    #[cfg(target_os = "linux")]
    #[test]
    fn a_move_to_another_drive_copies_compares_and_then_clears_the_old_place() {
        let shm = PathBuf::from(format!("/dev/shm/playvice-store-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&shm);
        let root = filled("far");
        let probe = root.join("probe");
        std::fs::write(&probe, "x").unwrap();
        let other_drive = std::fs::create_dir_all(&shm).is_ok() && std::fs::rename(&probe, shm.join("probe")).is_err();
        let _ = std::fs::remove_file(&probe);
        let _ = std::fs::remove_file(shm.join("probe"));
        if !other_drive {
            eprintln!("skipped: no second file system at /dev/shm");
            let _ = std::fs::remove_dir_all(&shm);
            let _ = std::fs::remove_dir_all(&root);
            return;
        }
        let dest = shm.join("PlayVice");
        let before = size(&root);
        // what a move that was cut short left behind does not stand in the way
        file(dest.join("data.part").join("half"), "half a copy");
        check(&root, &dest, true, &|_| Some(u64::MAX)).unwrap();
        // not enough room is said before anything moves
        assert!(check(&root, &dest, true, &|_| Some(10)).unwrap_err().contains("Not enough room"));
        let done = AtomicU64::new(0);
        assert_eq!(move_all(&root, &root, &dest, &done), Ok(None));
        assert_eq!(done.load(Ordering::Relaxed), before.bytes);
        assert_eq!(size(&dest), before);
        assert_eq!(size(&root), Sum::default());
        assert!(!dest.join("data.part").exists());
        assert_eq!(std::fs::read_link(dest.join("source")).unwrap(), PathBuf::from("/somewhere/else"));
        assert_eq!(pointed(&root), Some((dest.clone(), true)));
        // a move that cannot be finished leaves the old place whole: here the first place cannot take root.txt
        let blocked = temp("far-blocked");
        std::fs::create_dir_all(blocked.join(POINTER)).unwrap();
        let back = temp("far-back").join("PlayVice");
        assert!(move_all(&blocked, &dest, &back, &done).is_err());
        assert_eq!(size(&dest), before);
        assert_eq!(size(&back), Sum::default());
        for d in [&root, &shm, &blocked, back.parent().unwrap()] {
            let _ = std::fs::remove_dir_all(d);
        }
    }

    #[test]
    fn a_place_that_will_not_do_is_refused_with_its_reason() {
        let root = filled("refuse");
        let free = |_: &Path| Some(u64::MAX);
        assert!(check(&root, &root, false, &free).unwrap_err().contains("already"));
        assert!(check(&root, &root.join("data").join("x"), false, &free).unwrap_err().contains("inside"));
        assert!(check(&root, Path::new("relative"), false, &free).unwrap_err().contains("full path"));
        // a folder that holds another PlayVice's files is never mixed with
        let other = filled("refuse-other");
        assert!(check(&root, &other, false, &free).unwrap_err().contains("does not mix"));
        assert_eq!(std::fs::read_to_string(other.join("data").join("play.cfg")).unwrap(), "game_dir=/g\n");
        // a name in the first place that is not there (a drive that is not connected) is told apart
        file(root.join(POINTER), "/no/such/drive/PlayVice\n");
        assert_eq!(pointed(&root), Some((PathBuf::from("/no/such/drive/PlayVice"), false)));
        assert_eq!(dest_in(Path::new("/d/Games")), PathBuf::from("/d/Games/PlayVice"));
        assert_eq!(dest_in(Path::new("/d/playvice")), PathBuf::from("/d/playvice"));
        for d in [&root, &other] {
            let _ = std::fs::remove_dir_all(d);
        }
    }
}
