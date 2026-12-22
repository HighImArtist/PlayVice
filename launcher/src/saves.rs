//! A card's saves, taken out and put back: so that a player who switches cards, builds or PCs keeps them.
//! LarpCity keeps a title's saves in `data/<title>/saves` and `data/<title>/storage` of its data folder, with its
//! settings beside them (settings.ini). An export is a folder holding those; an import takes such a folder, the
//! data folder of another LarpCity install, or another card's, and keeps what was there before in save-backups/.

use std::path::{Path, PathBuf};

/// The title this launcher starts.
pub const TITLE: &str = "7952987A";
/// What of a title's folder is a player's own.
const PARTS: [&str; 3] = ["saves", "storage", "settings.ini"];

/// The title's folder of a card's data folder (`data/<card>`).
pub fn title_dir(card_data: &Path) -> PathBuf {
    card_data.join("data").join(TITLE)
}

/// Whether a title folder holds a save.
pub fn has_saves(title: &Path) -> bool {
    ["saves", "storage"].iter().any(|p| std::fs::read_dir(title.join(p)).is_ok_and(|mut d| d.next().is_some()))
}

/// The least a save is, in bytes: what a title keeps beside its saves (a profile, its settings) is far smaller.
const SAVE_BYTES: u64 = 32 * 1024;

/// How far a title folder's saves are. larp keeps a title's storage as containers and every write of one as a
/// folder `v<number>` in it: the numbers only grow, and a copy keeps them. `count` is the sum of the newest number
/// of every container that holds a save, `slots` how many those are, `bytes` what the whole saves folder holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mark {
    pub count: u64,
    pub slots: usize,
    pub bytes: u64,
}

impl Mark {
    /// What the one save is chosen by: the biggest save number, and of equal numbers the largest folder.
    pub fn rank(&self) -> (u64, u64) {
        (self.count, self.bytes)
    }
}

/// The share of another saves folder's size (in hundredths) under which a save is clearly the smaller one. A save
/// grows with the game: one of a game just begun was 340 KB, ones that were far 430 to 470 KB (12 December 2026).
/// It does not grow at every write: two that are both far differ by a few hundredths either way.
const CLEARLY: u64 = 85;

/// Whether a save is clearly smaller than another: a game that was begun again, beside one that is far.
pub fn smaller(a: &Mark, than: &Mark) -> bool {
    a.bytes * 100 < than.bytes * CLEARLY
}

/// A title folder's mark, or none when it holds no save.
pub fn mark(title: &Path) -> Option<Mark> {
    fn walk(dir: &Path, depth: u32, m: &mut Mark) {
        let Ok(entries) = std::fs::read_dir(dir) else { return };
        let dirs: Vec<PathBuf> = entries.flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect();
        let number = |p: &PathBuf| p.file_name()?.to_str()?.strip_prefix('v')?.parse::<u64>().ok();
        // a container: its newest write
        if let Some((n, newest)) = dirs.iter().filter_map(|p| Some((number(p)?, p))).max_by_key(|(n, _)| *n) {
            let bytes: u64 = std::fs::read_dir(newest).into_iter().flatten().flatten().filter_map(|e| e.metadata().ok()).filter(|d| d.is_file()).map(|d| d.len()).sum();
            if bytes >= SAVE_BYTES {
                m.count += n;
                m.slots += 1;
            }
        } else if depth > 0 {
            dirs.iter().for_each(|d| walk(d, depth - 1, m));
        }
    }
    let mut m = Mark { count: 0, slots: 0, bytes: 0 };
    walk(&title.join("saves"), 5, &mut m);
    m.bytes = crate::follow::size(&title.join("saves"));
    (m.slots > 0).then_some(m)
}

/// The game save a title folder was last written to: what it calls itself (the text in its header, as the game's
/// own list of saves shows it; none when there is none to read) and when it was written. None without a save.
pub fn told(title: &Path) -> Option<(Option<String>, std::time::SystemTime)> {
    fn walk(dir: &Path, depth: u32, best: &mut Option<(std::time::SystemTime, PathBuf)>) {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        let dirs: Vec<PathBuf> = entries
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.is_dir())
            .collect();
        let number = |p: &PathBuf| {
            p.file_name()?
                .to_str()?
                .strip_prefix('v')?
                .parse::<u64>()
                .ok()
        };
        if let Some((_, newest)) = dirs
            .iter()
            .filter_map(|p| Some((number(p)?, p)))
            .max_by_key(|(n, _)| *n)
        {
            let files: Vec<std::fs::Metadata> = std::fs::read_dir(newest)
                .into_iter()
                .flatten()
                .flatten()
                .filter_map(|e| e.metadata().ok())
                .filter(|d| d.is_file())
                .collect();
            let at = files.iter().filter_map(|d| d.modified().ok()).max();
            if let Some(at) =
                at.filter(|_| files.iter().map(|d| d.len()).sum::<u64>() >= SAVE_BYTES)
            {
                if best.as_ref().is_none_or(|(b, _)| at > *b) {
                    *best = Some((at, newest.clone()));
                }
            }
        } else if depth > 0 {
            dirs.iter().for_each(|d| walk(d, depth - 1, best));
        }
    }
    let mut best = None;
    walk(&title.join("saves"), 5, &mut best);
    let (at, dir) = best?;
    // the header is the small file beside the save: its name is the longest run of text in it (two bytes a letter)
    let name = std::fs::read_dir(&dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.metadata().is_ok_and(|d| d.is_file() && d.len() < 4096))
        .filter_map(|e| std::fs::read(e.path()).ok())
        .filter_map(|b| header_text(&b))
        .max_by_key(|t| t.chars().count());
    Some((name, at))
}

/// The longest run of readable text (UTF-16, little end first) of at least four letters in a save's header.
/// Latin, Greek and Cyrillic letters count as text: two bytes of the header's own numbers read as a letter of
/// another script far more often than a save is named in one.
fn header_text(bytes: &[u8]) -> Option<String> {
    let mut best = String::new();
    for start in 0..2 {
        let mut run = String::new();
        let units = bytes
            .get(start..)
            .unwrap_or_default()
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]));
        for c in char::decode_utf16(units).chain(std::iter::once(Ok('\0'))) {
            match c {
                Ok(c)
                    if !c.is_control()
                        && (c.is_alphanumeric() || c.is_ascii_punctuation() || c == ' ')
                        && (c as u32) < 0x530 =>
                {
                    run.push(c)
                }
                _ => {
                    if run.trim().chars().count() > best.chars().count() {
                        best = run.trim().to_string();
                    }
                    run.clear();
                }
            }
        }
    }
    (best.chars().count() >= 4 && best.chars().any(|c| c.is_alphabetic())).then_some(best)
}

/// How long ago a moment was, in words.
pub fn ago(at: std::time::SystemTime) -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(at)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let plural = |n: u64, what: &str| format!("{n} {what}{} ago", if n == 1 { "" } else { "s" });
    match secs {
        0..=89 => "just now".to_string(),
        90..=5_399 => plural((secs + 30) / 60, "minute"),
        5_400..=129_599 => plural((secs + 1_800) / 3_600, "hour"),
        _ => plural((secs + 43_200) / 86_400, "day"),
    }
}

/// Whether a save is further than the one a build has: the one with the bigger save number, and of equal numbers
/// the one with the larger folder. One that is clearly smaller is never further, whatever its number: a game that
/// is begun again in a build writes small saves under numbers that go on from the old ones. A build without a
/// save is behind every save.
pub fn further(theirs: &Mark, mine: Option<&Mark>) -> bool {
    mine.is_none_or(|m| smaller(m, theirs) || (!smaller(theirs, m) && theirs.rank() > m.rank()))
}

/// The title folders in a folder and `depth` levels under it: every folder whose `saves` holds a save of the game.
/// Those are a build's own, the ones an import kept (save-backups), an export, and a copy put there by hand.
pub fn scan(dir: &Path, depth: u32) -> Vec<PathBuf> {
    /// What holds no saves and can be large, the most folders of one folder that are looked at, and the most
    /// folders in all (a whole drive that was picked is not walked to its end).
    const SKIP: [&str; 13] = ["saves", "storage", "cache", "pipelines", "logs", "temp", "appdata", "update", "layers", "windows", "program files", "program files (x86)", "node_modules"];
    const WIDE: usize = 400;
    const MOST: usize = 20_000;
    fn look(dir: &Path, depth: u32, left: &mut usize, out: &mut Vec<PathBuf>) {
        if dir.join("saves").is_dir() && mark(dir).is_some() {
            out.push(dir.to_path_buf());
        }
        if depth == 0 {
            return;
        }
        for e in std::fs::read_dir(dir).into_iter().flatten().flatten().take(WIDE) {
            let name = e.file_name().to_string_lossy().to_lowercase();
            if *left > 0 && e.file_type().is_ok_and(|t| t.is_dir()) && !SKIP.contains(&name.as_str()) {
                *left -= 1;
                look(&e.path(), depth - 1, left, out);
            }
        }
    }
    let (mut out, mut left) = (Vec::new(), MOST);
    look(dir, depth, &mut left, &mut out);
    out.sort();
    out
}

/// The title folder a picked folder stands for: itself, or the one inside an export, a card's data folder or a
/// LarpCity install. Any other folder (a PlayVice's own, its data folder, a folder of backups or of exports)
/// stands for the save in it that is furthest: [`furthest`].
pub fn find(picked: &Path) -> Option<PathBuf> {
    let direct = [picked.to_path_buf(), picked.join(TITLE), picked.join("data").join(TITLE), picked.join("Larp").join("data").join(TITLE)];
    if let Some(d) = direct.iter().find(|d| has_saves(d)) {
        return Some(d.clone());
    }
    // the folder "saves" or "storage" itself was picked: the title folder is the one it is in
    let inner = picked.file_name().and_then(|n| n.to_str()).is_some_and(|n| ["saves", "storage"].iter().any(|p| n.eq_ignore_ascii_case(p)));
    if let Some(up) = picked.parent().filter(|up| inner && has_saves(up)) {
        return Some(up.to_path_buf());
    }
    if let Some(far) = furthest(&scan(picked, 6)) {
        return Some(far);
    }
    // one level down, for what holds no save of the game yet: a folder that holds exports, or another title's number
    let mut inside: Vec<PathBuf> = std::fs::read_dir(picked).ok()?.flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect();
    inside.sort();
    inside.into_iter().rev().find_map(|d| [d.clone(), d.join(TITLE)].into_iter().find(|t| has_saves(t)))
}

/// Of title folders, the one whose save is furthest: of the ones about as large as the largest, the biggest
/// number, and of equal numbers the largest folder.
pub fn furthest(titles: &[PathBuf]) -> Option<PathBuf> {
    let all: Vec<(&PathBuf, Mark)> = titles.iter().filter_map(|t| Some((t, mark(t)?))).collect();
    let largest = all.iter().map(|(_, m)| *m).max_by_key(|m| m.bytes)?;
    all.into_iter().rev().filter(|(_, m)| !smaller(m, &largest)).max_by_key(|(_, m)| m.rank()).map(|(t, _)| t.clone())
}

/// The saves of Leila's own launcher on this PC (Windows: `%LOCALAPPDATA%\Leila\data`, where it keeps them unless
/// its install folder was moved), given the folder `%LOCALAPPDATA%` names.
pub fn leila_in(local: &Path) -> Option<PathBuf> {
    find(&local.join("Leila").join("data"))
}

/// Saves other launchers keep on this PC: a name for each and its title folder.
pub fn elsewhere() -> Vec<(String, PathBuf)> {
    std::env::var_os("LOCALAPPDATA").and_then(|l| leila_in(Path::new(&l))).map(|d| ("Leila (its own launcher)".to_string(), d)).into_iter().collect()
}

fn copy_tree(from: &Path, to: &Path) -> std::io::Result<u64> {
    if from.is_file() {
        if let Some(p) = to.parent() {
            std::fs::create_dir_all(p)?;
        }
        std::fs::copy(from, to)?;
        // the time it was written comes along: it says when the save was last played
        if let (Ok(at), Ok(f)) = (std::fs::metadata(from).and_then(|m| m.modified()), std::fs::OpenOptions::new().append(true).open(to)) {
            let _ = f.set_modified(at);
        }
        return Ok(1);
    }
    std::fs::create_dir_all(to)?;
    let mut n = 0;
    for e in std::fs::read_dir(from)? {
        let e = e?;
        n += copy_tree(&e.path(), &to.join(e.file_name()))?;
    }
    Ok(n)
}

/// `yyyymmdd-hhmmss` of now (UTC), for a folder's name.
pub fn stamp() -> String {
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    stamp_of(secs)
}

pub fn stamp_of(secs: u64) -> String {
    let (days, rest) = (secs / 86_400, secs % 86_400);
    // days since 1970 to a date (Howard Hinnant's civil_from_days)
    let z = days as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let (d, m) = (doy - (153 * mp + 2) / 5 + 1, if mp < 10 { mp + 3 } else { mp - 9 });
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}{m:02}{d:02}-{:02}{:02}{:02}", rest / 3_600, rest % 3_600 / 60, rest % 60)
}

/// Copies a title's saves and settings into a new folder `PlayVice-saves-<name>-<time>` in `into`; gives that folder.
pub fn export(title: &Path, into: &Path, name: &str) -> Result<PathBuf, String> {
    if !has_saves(title) {
        return Err("This card has no saves yet.".into());
    }
    let out = into.join(format!("PlayVice-saves-{name}-{}", stamp()));
    copy_parts(title, &out.join(TITLE))?;
    Ok(out)
}

/// Copies what of a title folder is the player's own into another folder.
pub fn copy_parts(title: &Path, dest: &Path) -> Result<(), String> {
    for part in PARTS {
        let from = title.join(part);
        if from.exists() {
            copy_tree(&from, &dest.join(part)).map_err(|e| format!("{}: {e}", from.display()))?;
        }
    }
    Ok(())
}

/// Puts the saves of `from` (a title folder: [`find`]) in the place of a card's, whose own go to
/// `backups/<time>` first. The card's settings are left as they are unless it has none. Gives the backup's folder
/// when there was something to keep.
pub fn import(from: &Path, title: &Path, backups: &Path) -> Result<Option<PathBuf>, String> {
    if !has_saves(from) {
        return Err("No saves in that folder (it needs a folder \"saves\" or \"storage\").".into());
    }
    let same = from.canonicalize().ok().zip(title.canonicalize().ok()).is_some_and(|(a, b)| a == b);
    if same {
        return Err("Those are this card's own saves.".into());
    }
    let err = |p: &Path, e: std::io::Error| format!("{}: {e}", p.display());
    let mut kept = None;
    if has_saves(title) {
        let keep = backups.join(stamp());
        for part in ["saves", "storage"] {
            let have = title.join(part);
            if have.exists() {
                copy_tree(&have, &keep.join(part)).map_err(|e| err(&have, e))?;
            }
        }
        kept = Some(keep);
    }
    for part in ["saves", "storage"] {
        let (src, dst) = (from.join(part), title.join(part));
        if !src.exists() {
            continue;
        }
        // the new ones beside the old, then one in the other's place: a copy that stops halfway loses nothing
        let part_new = title.join(format!("{part}.new"));
        let _ = std::fs::remove_dir_all(&part_new);
        copy_tree(&src, &part_new).map_err(|e| err(&src, e))?;
        if dst.exists() {
            std::fs::remove_dir_all(&dst).map_err(|e| err(&dst, e))?;
        }
        std::fs::rename(&part_new, &dst).map_err(|e| err(&dst, e))?;
    }
    let (src, dst) = (from.join("settings.ini"), title.join("settings.ini"));
    if src.is_file() && !dst.exists() {
        std::fs::copy(&src, &dst).map_err(|e| err(&src, e))?;
    }
    Ok(kept)
}

/// The file in a saves file of Leila's launcher that says it is one, and what it says.
const LEILA_MARK: (&str, &str) = ("leila-saves.txt", "leila-saves 1");
/// The most a saves file holds, as Leila's launcher has it: entries and bytes.
const FILE_MAX: (usize, u64) = (20_000, 512 << 20);

/// Whether a name in a saves file is a save's: `<user>/<service>/<container>/v<number>/<file>` or a folder on
/// the way there, of plain names only. Nothing else is unpacked.
fn save_name(rel: &str) -> bool {
    let parts: Vec<&str> = rel.split('/').collect();
    let plain = |p: &&str| !p.is_empty() && *p != "." && *p != ".." && p.chars().all(|c| c.is_ascii_alphanumeric() || "~._-".contains(c));
    let user = parts[0].len() == 16 && parts[0].chars().all(|c| c.is_ascii_hexdigit());
    let version = parts.get(3).is_none_or(|v| v.strip_prefix('v').is_some_and(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit())));
    parts.len() <= 5 && parts.iter().all(plain) && user && version
}

/// Puts the saves of a saves file of Leila's launcher (its Settings, "Share and back up", Saves, Export: a zip of
/// its folder `saves`, `leila-saves.zip` unless it was renamed) in the place of a card's, as [`import`] does with a
/// folder: the card's own go to `backups/<time>` first, and its settings stay.
pub fn import_file(file: &Path, title: &Path, backups: &Path) -> Result<Option<PathBuf>, String> {
    let entries = crate::unzip::read(file, FILE_MAX.0, FILE_MAX.1).map_err(|e| format!("That is not a saves file of Leila's launcher: {e}."))?;
    if !entries.iter().any(|e| e.name == LEILA_MARK.0 && String::from_utf8_lossy(&e.bytes).trim() == LEILA_MARK.1) {
        return Err("That is not a saves file of Leila's launcher (Leila: Settings, Share and back up, Saves, Export).".into());
    }
    let saves: Vec<&crate::unzip::Entry> = entries.iter().filter(|e| e.name != LEILA_MARK.0 && !e.is_dir()).collect();
    if let Some(odd) = entries.iter().filter(|e| e.name != LEILA_MARK.0).find(|e| !save_name(e.name.trim_end_matches('/')) || (!e.is_dir() && e.name.split('/').count() != 5)) {
        return Err(format!("The saves file holds something that is not a save: {}.", odd.name));
    }
    if saves.is_empty() {
        return Err("The saves file is empty.".into());
    }
    // unpacked beside the backups first, then brought in as any folder of saves is
    let part = backups.join("incoming.part");
    let _ = std::fs::remove_dir_all(&part);
    let unpack = || -> std::io::Result<()> {
        for e in &saves {
            let to = part.join("saves").join(&e.name);
            std::fs::create_dir_all(to.parent().unwrap_or(&part))?;
            std::fs::write(&to, &e.bytes)?;
        }
        Ok(())
    };
    let done = unpack().map_err(|e| format!("{}: {e}", part.display())).and_then(|_| import(&part, title, backups));
    let _ = std::fs::remove_dir_all(&part);
    done
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_saves_of_leilas_own_launcher_are_found() {
        let local = std::env::temp_dir().join(format!("playvice-leila-saves-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&local);
        assert_eq!(leila_in(&local), None);
        let title = local.join("Leila").join("data").join(TITLE);
        std::fs::create_dir_all(title.join("saves").join("slot1")).unwrap();
        std::fs::create_dir_all(local.join("Leila").join("data").join("00000000")).unwrap();
        assert_eq!(leila_in(&local), Some(title.clone()));
        // picked one folder too deep, the title folder is still found
        assert_eq!(find(&title.join("saves")), Some(title.clone()));
        assert_eq!(find(&title.join("saves").join("slot1")), None);
        let _ = std::fs::remove_dir_all(&local);
    }

    #[test]
    fn a_saves_file_of_leilas_launcher_is_brought_in() {
        let root = std::env::temp_dir().join(format!("playvice-leila-file-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let (title, backups) = (title_dir(&root.join("data/cnf-130")), root.join("data/cnf-130/save-backups"));
        std::fs::create_dir_all(title.join("saves/0009000000000001/old")).unwrap();
        std::fs::write(title.join("saves/0009000000000001/old/x"), "old").unwrap();
        std::fs::write(title.join("settings.ini"), "mine").unwrap();
        let slot = "0009000000000001/00000000-0000-0000-0000-00007952987a/SARC0015~f3ad35e1a05a7da0";
        let (blob, manifest) = (vec![3u8; 100_000], b"m".to_vec());
        let dirs = ["0009000000000001/".to_string(), format!("{slot}/"), format!("{slot}/v412/")];
        let (a, b) = (format!("{slot}/v412/0"), format!("{slot}/v412/manifest"));
        let mut entries: Vec<(&str, &[u8], bool)> = vec![("leila-saves.txt", b"leila-saves 1\n", true)];
        entries.extend(dirs.iter().map(|d| (d.as_str(), &b""[..], false)));
        entries.extend([(a.as_str(), blob.as_slice(), true), (b.as_str(), manifest.as_slice(), true)]);
        let file = root.join("leila-saves.zip");
        std::fs::write(&file, crate::unzip::pack(&entries)).unwrap();
        // the file's saves take the card's place, whose own are kept; its settings stay
        let kept = import_file(&file, &title, &backups).unwrap().unwrap();
        assert_eq!(std::fs::read_to_string(kept.join("saves/0009000000000001/old/x")).unwrap(), "old");
        assert!(!title.join("saves/0009000000000001/old").exists());
        assert_eq!(std::fs::read(title.join("saves").join(&a)).unwrap().len(), 100_000);
        assert_eq!(mark(&title), Some(Mark { count: 412, slots: 1, bytes: 100_001 }));
        assert_eq!(std::fs::read_to_string(title.join("settings.ini")).unwrap(), "mine");
        assert!(!backups.join("incoming.part").exists());
        // not such a file: another zip, a path that leaves the folder, a file that is no zip
        let other = root.join("other.zip");
        std::fs::write(&other, crate::unzip::pack(&[(a.as_str(), blob.as_slice(), true)])).unwrap();
        assert!(import_file(&other, &title, &backups).unwrap_err().contains("not a saves file"));
        for name in ["../../evil", "0009000000000001/../../../evil/v1/0", "C:/evil", "0009000000000001/a/b/v1/c/d", "0009000000000001/a/b/c/0"] {
            std::fs::write(&other, crate::unzip::pack(&[("leila-saves.txt", b"leila-saves 1\n", true), (name, b"x", false)])).unwrap();
            assert!(import_file(&other, &title, &backups).unwrap_err().contains("not a save"), "{name}");
        }
        std::fs::write(&other, "text").unwrap();
        assert!(import_file(&other, &title, &backups).is_err());
        assert_eq!(mark(&title), Some(Mark { count: 412, slots: 1, bytes: 100_001 }));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_save_is_as_far_as_its_newest_writes() {
        let root = std::env::temp_dir().join(format!("playvice-mark-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let write = |title: &str, container: &str, v: u32, bytes: usize| {
            let dir = root.join(title).join("saves/0009/guid").join(container).join(format!("v{v}"));
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(dir.join("0"), vec![7u8; bytes]).unwrap();
        };
        // a profile and settings only: no save
        write("new", "Player~1", 3, 2000);
        write("new", "Settings~2", 9, 7000);
        assert_eq!(mark(&root.join("new")), None);
        assert_eq!(mark(&root.join("nothing")), None);
        // two saves, the newest write of each counts; the small containers do not
        write("far", "Player~1", 54, 2000);
        write("far", "Slot15~3", 1227, 400_000);
        write("far", "Slot15~3", 1228, 400_000);
        write("far", "Slot0~4", 7, 400_000);
        let far = mark(&root.join("far")).unwrap();
        // the folder is all of it: the profile, both saves and the older write that is still there
        assert_eq!(far, Mark { count: 1235, slots: 2, bytes: 1_202_000 });
        write("near", "Slot15~3", 840, 1_200_000);
        let near = mark(&root.join("near")).unwrap();
        assert!(further(&far, Some(&near)) && !further(&near, Some(&far)) && !further(&far, Some(&far)));
        assert!(further(&near, None));
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_save_tells_its_name_and_its_time() {
        let root = std::env::temp_dir().join(format!("playvice-told-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        assert!(told(&root).is_none());
        let slot = root.join("saves/0009/guid/Slot15~3/v12");
        std::fs::create_dir_all(&slot).unwrap();
        std::fs::write(slot.join("0"), vec![7u8; 100_000]).unwrap();
        // no header: a save without a name
        assert_eq!(told(&root).unwrap().0, None);
        let mut header = vec![1u8, 0, 0, 0, 9, 9];
        header.extend(
            "(Autosave) A Test Mission"
                .encode_utf16()
                .flat_map(u16::to_le_bytes),
        );
        header.extend([0, 0, 3, 0, 0xFF, 0xFF]);
        std::fs::write(slot.join("1"), &header).unwrap();
        let (name, at) = told(&root).unwrap();
        assert_eq!(name.as_deref(), Some("(Autosave) A Test Mission"));
        assert_eq!(ago(at), "just now");
        assert_eq!(
            ago(std::time::SystemTime::now() - std::time::Duration::from_secs(3 * 3600 + 60)),
            "3 hours ago"
        );
        assert_eq!(
            ago(std::time::SystemTime::now() - std::time::Duration::from_secs(60 * 60 * 24 * 2)),
            "2 days ago"
        );
        assert_eq!(
            ago(std::time::SystemTime::now() - std::time::Duration::from_secs(100)),
            "2 minutes ago"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn the_clearly_larger_save_is_further_whatever_its_number() {
        let save = |count, bytes| Mark { count, slots: 1, bytes };
        // the saves of 12 December 2026: a game just begun, and ones that are far
        let (begun, far, later, latest) = (save(1300, 339_712), save(849, 427_328), save(1242, 472_848), save(1266, 450_688));
        // a game begun again in a build that had a save has the higher number and is not further
        assert!(smaller(&begun, &far) && further(&far, Some(&begun)) && !further(&begun, Some(&far)));
        // about as large: the number says it, also when the newer one is the smaller
        assert!(!smaller(&latest, &later) && further(&latest, Some(&later)) && !further(&later, Some(&latest)));
        assert!(further(&later, Some(&far)) && !further(&far, Some(&later)));
        assert!(!further(&far, Some(&far)));
        // the same number: the larger folder
        let (a, b) = (save(1295, 996_000), save(1295, 1_020_000));
        assert!(further(&b, Some(&a)) && !further(&a, Some(&b)));
    }

    #[test]
    fn saves_are_found_wherever_they_were_put() {
        let root = std::env::temp_dir().join(format!("playvice-scan-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let save = |title: PathBuf| {
            let dir = title.join("saves/0009/guid/Slot15~3/v12");
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(dir.join("0"), vec![7u8; 40_000]).unwrap();
            title
        };
        let data = root.join("data");
        // a build's own, one an import kept, one copied a level too high, one in a copy of a whole folder
        let own = save(title_dir(&data.join("cnf-130")));
        let kept = save(data.join("cnf-130/save-backups/20261212-022833"));
        let high = save(data.join("cnf-rc"));
        let copy = save(title_dir(&data.join("old/data/cnf-130")));
        // not saves: a profile only, and what is in a cache
        std::fs::create_dir_all(data.join("cnf-rc/data").join(TITLE).join("saves/0009/guid/Player~1/v3")).unwrap();
        save(data.join("cnf-rc/cache/x"));
        let mut all = vec![own.clone(), kept.clone(), high, copy];
        all.sort();
        assert_eq!(scan(&data, 6), all);
        // a picked folder that is no title folder stands for the furthest save in it: PlayVice's own folder, its
        // data folder, a build's folder of backups
        let far = |title: &Path, v: u32, bytes: usize| {
            let dir = title.join(format!("saves/0009/guid/Slot15~3/v{v}"));
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(dir.join("0"), vec![7u8; bytes]).unwrap();
        };
        far(&kept, 849, 450_000);
        far(&own, 1300, 340_000);
        assert_eq!(find(&root), Some(kept.clone()));
        assert_eq!(find(&data), Some(kept.clone()));
        assert_eq!(find(&data.join("cnf-130/save-backups")), Some(kept.clone()));
        // a build's own folder is still that build's save
        assert_eq!(find(&data.join("cnf-130")), Some(own));
        assert!(scan(&data, 1).len() == 1 && scan(&root.join("none"), 6).is_empty());
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn saves_go_out_and_come_back_and_what_was_there_is_kept() {
        let root = std::env::temp_dir().join(format!("playvice-saves-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let a = title_dir(&root.join("data/cnf-130"));
        std::fs::create_dir_all(a.join("saves/slot1")).unwrap();
        std::fs::create_dir_all(a.join("storage")).unwrap();
        std::fs::write(a.join("saves/slot1/save.bin"), "A").unwrap();
        std::fs::write(a.join("storage/profile"), "P").unwrap();
        std::fs::write(a.join("settings.ini"), "frame_rate = 30\n").unwrap();
        assert!(has_saves(&a));
        // out: a folder with the title's number in it
        let out = export(&a, &root.join("out"), "cnf-130").unwrap();
        assert!(out.join(TITLE).join("saves/slot1/save.bin").is_file() && out.join(TITLE).join("settings.ini").is_file());
        assert_eq!(find(&out).unwrap(), out.join(TITLE));
        assert_eq!(find(&root.join("out")).unwrap(), out.join(TITLE));
        assert_eq!(find(&root.join("data/cnf-130")).unwrap(), a);
        // in: another card's saves give way and are kept
        let b = title_dir(&root.join("data/cnf-rc"));
        std::fs::create_dir_all(b.join("saves")).unwrap();
        std::fs::write(b.join("saves/old.bin"), "B").unwrap();
        std::fs::write(b.join("settings.ini"), "frame_rate = 60\n").unwrap();
        let kept = import(&find(&out).unwrap(), &b, &root.join("data/cnf-rc/save-backups")).unwrap().unwrap();
        assert_eq!(std::fs::read_to_string(kept.join("saves/old.bin")).unwrap(), "B");
        assert_eq!(std::fs::read_to_string(b.join("saves/slot1/save.bin")).unwrap(), "A");
        assert!(!b.join("saves/old.bin").exists() && b.join("storage/profile").is_file());
        // its own settings stay
        assert_eq!(std::fs::read_to_string(b.join("settings.ini")).unwrap(), "frame_rate = 60\n");
        // not from itself, not from an empty folder; a card without saves has nothing to export
        assert!(import(&b, &b, &root.join("x")).is_err());
        assert!(import(&root.join("out"), &b, &root.join("x")).is_err());
        assert!(export(&title_dir(&root.join("data/none")), &root.join("out"), "none").is_err());
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_time_is_written_as_a_date() {
        assert_eq!(stamp_of(0), "19700101-000000");
        assert_eq!(stamp_of(1_796_939_212), "20261210-214652");
        assert_eq!(stamp_of(951_782_400), "20000229-000000");
    }
}
