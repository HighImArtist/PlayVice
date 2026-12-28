//! Installs a player already has: PlayVice starts them where they stand and copies nothing, so their pipelines,
//! saves and settings stay what they were, and their own launcher keeps working beside PlayVice. Windows only for
//! now.
//!
//! Two kinds are known:
//! - LarpCity as its makers pack it for Windows: a folder with `bin\larp.exe`, and `cache`, `data` and `logs`
//!   beside `bin` (what its own `3-Play-...bat` files set). It gets cards of its own and is started as PlayVice
//!   starts its own LarpCity cards, with those folders.
//! - Leila with its own launcher (github.com/tshadofr/Leila, GPL-3.0-or-later): `engine\leila.exe`, with
//!   `cache`, `data`, `home` and `nvidia` beside `engine`, by default in `%LOCALAPPDATA%\Leila`; the launcher's
//!   file `%APPDATA%\Leila\config.json` names the folder and the game. It gets no card of its own: it is where
//!   Leila's cards (leila.rs) keep their pipelines, saves and settings, and its engine is the one they start until
//!   PlayVice has built its own. Leila's launcher is not started and its choices are not read.
//!
//! Leila's install is found by itself, and each start looks for both kinds in the usual places (`search`): the
//! drives' first folders, Games, the desktop and the downloads. On Windows one that is found is put in the Library
//! once (`take_in`); on every system its saves and pipelines are there for PlayVice's own builds (follow.rs). Any
//! other is added in the Library, which writes its folder to `data/installs.txt`. Nothing here ever deletes an
//! install or changes its program.

use std::path::{Path, PathBuf};

use crate::layers::{self, Layer};
use crate::system::Os;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Larp,
    Leila,
}

/// One install: the start of its cards' ids, what it is, and its folder.
#[derive(Clone, Debug, PartialEq)]
pub struct Install {
    pub stem: String,
    pub kind: Kind,
    pub root: PathBuf,
    /// Found by itself (Leila's own install), not written in data/installs.txt.
    pub found: bool,
}

impl Install {
    /// Its program.
    pub fn exe(&self) -> PathBuf {
        match self.kind {
            Kind::Leila => self.root.join("engine").join("leila.exe"),
            Kind::Larp => {
                let bin = self.root.join("bin");
                if bin.join("larp.exe").is_file() || !bin.join("larp-amd.exe").is_file() {
                    bin.join("larp.exe")
                } else {
                    bin.join("larp-amd.exe")
                }
            }
        }
    }

    /// Its cards' ids, one for each console: LarpCity's own, and for Leila the cards PlayVice always has.
    pub fn ids(&self) -> Vec<String> {
        match self.kind {
            Kind::Larp => vec![format!("{}-s", self.stem), format!("{}-x", self.stem)],
            Kind::Leila => vec!["leila-s".to_string(), "leila-x".to_string()],
        }
    }

    /// Where it keeps what it writes (`data` and `cache`): beside its program's folder, or in `Larp` there as
    /// larp's Linux scripts have it.
    pub fn home(&self) -> PathBuf {
        let inner = self.root.join("Larp");
        if self.kind == Kind::Larp && !self.root.join("data").is_dir() && inner.join("data").is_dir() {
            inner
        } else {
            self.root.clone()
        }
    }

    pub fn name(&self) -> String {
        match self.kind {
            Kind::Larp => "LarpCity, your install".to_string(),
            Kind::Leila => "Leila, your install".to_string(),
        }
    }
}

/// The install a card belongs to.
pub fn of<'a>(list: &'a [Install], id: &str) -> Option<&'a Install> {
    list.iter().find(|a| a.stem == id || a.ids().iter().any(|i| i == id))
}

/// Whether a card is an install's.
pub fn is(id: &str) -> bool {
    id.starts_with("own-")
}

/// What a picked folder is: the install's own folder and its kind. The folder itself, or one named Larp or
/// Leila in it, or the one above a picked `bin` or `engine`.
pub fn recognise(dir: &Path) -> Option<(Kind, PathBuf)> {
    let mut tries = vec![dir.to_path_buf(), dir.join("Leila"), dir.join("Larp")];
    if dir.file_name().is_some_and(|n| n.eq_ignore_ascii_case("bin") || n.eq_ignore_ascii_case("engine")) {
        tries.extend(dir.parent().map(Path::to_path_buf));
    }
    tries.into_iter().find_map(|d| {
        if d.join("engine").join("leila.exe").is_file() {
            Some((Kind::Leila, d))
        } else if d.join("bin").join("larp.exe").is_file() || d.join("bin").join("larp-amd.exe").is_file() {
            Some((Kind::Larp, d))
        } else {
            None
        }
    })
}

fn list_file(root: &Path) -> PathBuf {
    root.join("data").join("installs.txt")
}

/// A short, lasting mark for a folder (FNV-1a of its path, case left out as Windows does).
fn mark(dir: &Path) -> String {
    let mut h: u32 = 0x811c_9dc5;
    for b in dir.to_string_lossy().to_lowercase().bytes() {
        h = (h ^ b as u32).wrapping_mul(0x0100_0193);
    }
    format!("{h:08x}")
}

fn stem(kind: Kind, dir: &Path) -> String {
    format!("own-{}-{}", if kind == Kind::Leila { "leila" } else { "larp" }, mark(dir))
}

/// Leila's own install, from its launcher's file (the folder it names) or, without one, the folder it uses unless
/// told otherwise. `roaming` and `local` are the folders %APPDATA% and %LOCALAPPDATA% name.
pub fn leila_found(roaming: Option<&Path>, local: Option<&Path>) -> Option<PathBuf> {
    let named = roaming.and_then(leila_config).and_then(|c| c.install_dir).map(PathBuf::from);
    [named, local.map(|l| l.join("Leila"))].into_iter().flatten().find(|d| d.join("engine").join("leila.exe").is_file())
}

/// Every install PlayVice knows on this PC: Leila's own when it is there, then those of data/installs.txt whose
/// folder still holds a program.
pub fn all(root: &Path, os: Os, shown: bool) -> Vec<Install> {
    // elsewhere only for a picture of the design: nothing of it starts there
    if os != Os::Windows && !shown {
        return Vec::new();
    }
    let env = |k: &str| std::env::var_os(k).map(PathBuf::from);
    listed(root, leila_found(env("APPDATA").as_deref(), env("LOCALAPPDATA").as_deref()))
}

fn listed(root: &Path, leila: Option<PathBuf>) -> Vec<Install> {
    let mut out: Vec<Install> =
        leila.into_iter().map(|d| Install { stem: stem(Kind::Leila, &d), kind: Kind::Leila, root: d, found: true }).collect();
    for line in std::fs::read_to_string(list_file(root)).unwrap_or_default().lines().map(str::trim).filter(|l| !l.is_empty()) {
        if let Some((kind, dir)) = recognise(Path::new(line)) {
            let stem = stem(kind, &dir);
            if !out.iter().any(|a| a.stem == stem) {
                out.push(Install { stem, kind, root: dir, found: false });
            }
        }
    }
    out
}

/// Adds the install of a picked folder to the list. Gives its first card's id.
pub fn add(root: &Path, picked: &Path, known: &[Install]) -> Result<String, String> {
    let (kind, dir) = recognise(picked)
        .ok_or("No LarpCity or Leila install in that folder: it needs bin\\larp.exe or engine\\leila.exe in it.")?;
    if dir.starts_with(root.join("layers")) {
        return Err("That is one of PlayVice's own builds: it is in the Library already.".into());
    }
    let stem = stem(kind, &dir);
    let first = |a: &Install| a.ids().remove(0);
    if let Some(a) = known.iter().find(|a| a.stem == stem) {
        return Ok(first(a));
    }
    let file = list_file(root);
    let mut text = std::fs::read_to_string(&file).unwrap_or_default();
    if !text.is_empty() && !text.ends_with('\n') {
        text.push('\n');
    }
    text.push_str(&format!("{}\n", dir.display()));
    std::fs::create_dir_all(root.join("data"))
        .and_then(|_| std::fs::write(&file, text))
        .map_err(|e| format!("{}: {e}", file.display()))?;
    Ok(first(&Install { stem, kind, root: dir, found: false }))
}

/// Takes an install out of the list. The install itself is not touched.
pub fn forget(root: &Path, a: &Install) -> Result<(), String> {
    let file = list_file(root);
    let text = std::fs::read_to_string(&file).unwrap_or_default();
    let kept: String = text
        .lines()
        .filter(|l| recognise(Path::new(l.trim())).is_none_or(|(k, d)| stem(k, &d) != a.stem))
        .map(|l| format!("{l}\n"))
        .collect();
    std::fs::write(&file, kept).map_err(|e| format!("{}: {e}", file.display()))
}

/// Folders a search does not go into.
const SKIP: [&str; 11] = [
    "windows",
    "program files",
    "program files (x86)",
    "programdata",
    "$recycle.bin",
    "system volume information",
    "recovery",
    "perflogs",
    "node_modules",
    "lost+found",
    "appdata",
];
/// The most folders of one folder a search looks at.
const WIDE: usize = 400;

/// The installs in `roots` (each a folder and how many levels under it are looked at), without what is in `not`:
/// PlayVice's own folder, whose builds are its cards already.
#[cfg(test)]
pub fn search_in(roots: &[(PathBuf, u32)], not: &Path) -> Vec<Install> {
    walk(roots, not).0
}

/// Whether a folder is a PlayVice's: its program, with what it builds or keeps beside it.
fn playvice(dir: &Path) -> bool {
    (dir.join("PlayVice.exe").is_file() || dir.join("PlayVice").is_file())
        && (dir.join("layers").is_dir() || dir.join("data").is_dir())
}

/// What is in `roots`: the installs, and the folders of other PlayVices (an older one, a second copy), whose
/// builds' saves and pipelines are there for this one's (follow.rs).
fn walk(roots: &[(PathBuf, u32)], not: &Path) -> (Vec<Install>, Vec<PathBuf>) {
    fn look(dir: &Path, depth: u32, not: &Path, out: &mut Vec<Install>, others: &mut Vec<PathBuf>) {
        if dir.starts_with(not) {
            return;
        }
        // another PlayVice's folder: its builds are that one's
        if playvice(dir) {
            if !others.iter().any(|o| o == dir) {
                others.push(dir.to_path_buf());
            }
            return;
        }
        // the folder itself (a Leila or Larp in it is looked at one level down)
        if let Some((kind, root)) = recognise(dir).filter(|(_, root)| root == dir) {
            let stem = stem(kind, &root);
            if !root.starts_with(not) && !out.iter().any(|a| a.stem == stem) {
                out.push(Install { stem, kind, root, found: true });
            }
            return;
        }
        if depth == 0 {
            return;
        }
        for e in std::fs::read_dir(dir).into_iter().flatten().flatten().take(WIDE) {
            let name = e.file_name().to_string_lossy().to_lowercase();
            if name.starts_with('.') || SKIP.contains(&name.as_str()) || !e.file_type().is_ok_and(|t| t.is_dir()) {
                continue;
            }
            look(&e.path(), depth - 1, not, out, others);
        }
    }
    let (mut out, mut others) = (Vec::new(), Vec::new());
    for (dir, depth) in roots {
        look(dir, *depth, not, &mut out, &mut others);
    }
    (out, others)
}

/// The usual places of an install on this system.
pub fn search_roots(os: Os) -> Vec<(PathBuf, u32)> {
    let env = |k: &str| std::env::var_os(k).map(PathBuf::from);
    let mut roots = Vec::new();
    if os == Os::Windows {
        for drive in ('C'..='Z').map(|l| PathBuf::from(format!("{l}:\\"))).filter(|d| d.is_dir()) {
            roots.push((drive.join("Games"), 2));
            roots.push((drive, 2));
        }
        if let Some(home) = env("USERPROFILE") {
            roots.extend(["Desktop", "Downloads", "Documents"].map(|d| (home.join(d), 2)));
        }
    } else {
        if let Some(home) = env("HOME") {
            roots.extend(["Games", "Desktop", "Downloads"].map(|d| (home.join(d), 2)));
            roots.push((home, 1));
        }
        // other drives, where the desktop or the player mounts them
        let user = std::env::var("USER").unwrap_or_default();
        for base in [PathBuf::from("/run/media").join(&user), PathBuf::from("/media").join(&user), PathBuf::from("/mnt")] {
            for drive in std::fs::read_dir(&base).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.is_dir()) {
                roots.push((drive.join("Games"), 2));
                roots.push((drive, 1));
            }
        }
    }
    roots
}

/// Looks for installs and other PlayVice folders on this PC, in the usual places. It reads folder names only.
/// `own` is the folder a PlayVice keeps its files in when nothing is beside its program: an older PlayVice
/// that ran from somewhere else has its builds there. A folder whose files were moved (root.txt) counts as the
/// one it names.
pub fn search(os: Os, root: &Path, own: Option<PathBuf>) -> (Vec<Install>, Vec<PathBuf>) {
    let (found, mut others) = walk(&search_roots(os), root);
    others.extend(own.filter(|o| o.join("data").is_dir()));
    // the same folder under another spelling (a link, other capitals) is the same folder
    let same = |a: &Path, b: &Path| a == b || a.canonicalize().ok().zip(b.canonicalize().ok()).is_some_and(|(a, b)| a == b);
    let mut folders: Vec<PathBuf> = Vec::new();
    for o in others {
        let o = crate::store::pointed(&o).filter(|(_, there)| *there).map(|(dir, _)| dir).unwrap_or(o);
        if !same(&o, root) && !folders.iter().any(|f| same(f, &o)) {
            folders.push(o);
        }
    }
    (found, folders)
}

fn seen_file(root: &Path) -> PathBuf {
    root.join("data").join("installs-seen.txt")
}

/// Puts the found installs in the list that were never in it: each once (data/installs-seen.txt remembers them),
/// so one the player took out of the Library stays out. A found Leila only while no Leila is known: Leila's cards
/// use one. Gives the folders that were added.
pub fn take_in(root: &Path, found: &[Install], known: &[Install]) -> Vec<PathBuf> {
    let seen = std::fs::read_to_string(seen_file(root)).unwrap_or_default();
    let mut known = known.to_vec();
    let mut added = Vec::new();
    for a in found {
        if seen.lines().any(|l| l.trim() == a.stem)
            || known.iter().any(|k| k.stem == a.stem)
            || (a.kind == Kind::Leila && known.iter().any(|k| k.kind == Kind::Leila))
        {
            continue;
        }
        if add(root, &a.root, &known).is_ok() {
            known.push(a.clone());
            added.push(a.root.clone());
        }
    }
    // every install that was in the list is seen: found ones, and those the player added
    let mut text = seen.clone();
    for a in known.iter().filter(|a| !seen.lines().any(|l| l.trim() == a.stem)) {
        text.push_str(&format!("{}\n", a.stem));
    }
    if text != seen {
        let _ = std::fs::create_dir_all(root.join("data")).and_then(|_| std::fs::write(seen_file(root), text));
    }
    added
}

fn leak(s: String) -> &'static str {
    Box::leak(s.into_boxed_str())
}

/// The installs' cards. A card's file is its program's full path: joined to layers/ it stays that path. A Leila
/// install has none: Leila's cards are PlayVice's own, and use it.
pub fn cards(list: &[Install]) -> Vec<Layer> {
    let mut out = Vec::new();
    for a in list.iter().filter(|a| a.kind == Kind::Larp) {
        let file = leak(a.exe().to_string_lossy().into_owned());
        let note = leak(format!("Played where it stands, pipelines, saves and settings as they are: {}", a.root.display()));
        for id in a.ids() {
            let label = format!("{}, Series {}", a.name(), if id.ends_with("-s") { "S" } else { "X" });
            out.push(Layer { id: leak(id), label: leak(label), note, file, linux: false, windows: true, made_for: None });
        }
    }
    out
}

/// The game folder an install was last started with, for a PlayVice that has none yet: Leila's launcher keeps it
/// in its file, LarpCity's scripts in game-dir.txt.
pub fn game_dir_hint(list: &[Install]) -> Option<PathBuf> {
    list.iter()
        .find_map(|a| match a.kind {
            Kind::Leila => {
                std::env::var_os("APPDATA").and_then(|r| leila_config(Path::new(&r))).and_then(|c| c.game_dir).map(PathBuf::from)
            }
            Kind::Larp => {
                std::fs::read_to_string(a.root.join("game-dir.txt")).ok().map(|t| PathBuf::from(t.trim().trim_matches('"')))
            }
        })
        .filter(|d| d.join(layers::GAME_EXE).is_file())
}

// ------------------------------------------------------------------------------------------ Leila's launcher file

/// A value of a JSON text.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Json {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<Json>),
    Obj(Vec<(String, Json)>),
}

impl Json {
    pub(crate) fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Json::Obj(fields) => fields.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }
    pub(crate) fn text(&self) -> Option<&str> {
        match self {
            Json::Str(s) => Some(s),
            _ => None,
        }
    }
}

/// A small reader for the launcher's file: enough of JSON for what such a file holds.
struct Reader<'a> {
    s: &'a [u8],
    at: usize,
}

impl Reader<'_> {
    fn space(&mut self) {
        while self.s.get(self.at).is_some_and(|b| b.is_ascii_whitespace()) {
            self.at += 1;
        }
    }
    fn take(&mut self, b: u8) -> Option<()> {
        self.space();
        (self.s.get(self.at) == Some(&b)).then(|| self.at += 1)
    }
    fn word(&mut self, w: &str, v: Json) -> Option<Json> {
        self.s[self.at..].starts_with(w.as_bytes()).then(|| {
            self.at += w.len();
            v
        })
    }
    fn string(&mut self) -> Option<String> {
        self.take(b'"')?;
        let mut out = Vec::new();
        loop {
            let b = *self.s.get(self.at)?;
            self.at += 1;
            match b {
                b'"' => return String::from_utf8(out).ok(),
                b'\\' => {
                    let e = *self.s.get(self.at)?;
                    self.at += 1;
                    match e {
                        b'n' => out.push(b'\n'),
                        b't' => out.push(b'\t'),
                        b'r' => out.push(b'\r'),
                        b'b' => out.push(8),
                        b'f' => out.push(12),
                        b'u' => {
                            let hex = std::str::from_utf8(self.s.get(self.at..self.at + 4)?).ok()?;
                            self.at += 4;
                            let c = char::from_u32(u32::from_str_radix(hex, 16).ok()?).unwrap_or('\u{fffd}');
                            out.extend(c.to_string().as_bytes());
                        }
                        other => out.push(other),
                    }
                }
                other => out.push(other),
            }
        }
    }
    fn value(&mut self, depth: u32) -> Option<Json> {
        if depth > 32 {
            return None;
        }
        self.space();
        match *self.s.get(self.at)? {
            b'{' => {
                self.at += 1;
                let mut fields = Vec::new();
                if self.take(b'}').is_some() {
                    return Some(Json::Obj(fields));
                }
                loop {
                    let k = self.string()?;
                    self.take(b':')?;
                    fields.push((k, self.value(depth + 1)?));
                    if self.take(b',').is_none() {
                        return self.take(b'}').map(|_| Json::Obj(fields));
                    }
                }
            }
            b'[' => {
                self.at += 1;
                let mut items = Vec::new();
                if self.take(b']').is_some() {
                    return Some(Json::Arr(items));
                }
                loop {
                    items.push(self.value(depth + 1)?);
                    if self.take(b',').is_none() {
                        return self.take(b']').map(|_| Json::Arr(items));
                    }
                }
            }
            b'"' => self.string().map(Json::Str),
            b't' => self.word("true", Json::Bool(true)),
            b'f' => self.word("false", Json::Bool(false)),
            b'n' => self.word("null", Json::Null),
            _ => {
                let from = self.at;
                while self.s.get(self.at).is_some_and(|b| b.is_ascii_digit() || b"+-.eE".contains(b)) {
                    self.at += 1;
                }
                std::str::from_utf8(&self.s[from..self.at]).ok()?.parse().ok().map(Json::Num)
            }
        }
    }
}

pub(crate) fn json(text: &str) -> Option<Json> {
    Reader { s: text.trim_start_matches('\u{feff}').as_bytes(), at: 0 }.value(0)
}

/// What PlayVice reads of the file Leila's launcher keeps: the game it was last started with and where Leila is.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LeilaConfig {
    pub game_dir: Option<String>,
    pub install_dir: Option<String>,
}

fn leila_config_of(text: &str) -> Option<LeilaConfig> {
    let j = json(text)?;
    let path = |k: &str| j.get(k).and_then(Json::text).filter(|s| !s.is_empty()).map(str::to_string);
    Some(LeilaConfig { game_dir: path("gameDir"), install_dir: path("installDir") })
}

/// The launcher's file under the folder %APPDATA% names.
fn leila_config(roaming: &Path) -> Option<LeilaConfig> {
    leila_config_of(&std::fs::read_to_string(roaming.join("Leila").join("config.json")).ok()?)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("playvice-installs-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn file(path: PathBuf) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, "x").unwrap();
    }

    #[test]
    fn the_launchers_file_names_the_game_and_the_install() {
        let text = r#"{"gameDir":"D:\\Games\\Build","installDir":"C:\\Users\\a b\\AppData\\Local\\Leila","options":{"preset":"high","console":"series-x","fpsCap":60,"modMenu":false,"graphics":{"grass":1.5,"fog":"normal","list":[1,2,{"a":null}]}},"preloaded":null}"#;
        let c = leila_config_of(text).unwrap();
        assert_eq!(c.game_dir.as_deref(), Some("D:\\Games\\Build"));
        assert_eq!(c.install_dir.as_deref(), Some("C:\\Users\\a b\\AppData\\Local\\Leila"));
        assert_eq!(leila_config_of("{}").unwrap(), LeilaConfig::default());
        assert_eq!(leila_config_of("not json"), None);
    }

    #[test]
    fn installs_in_the_usual_places_are_found_and_taken_in_once() {
        let root = temp("search-root");
        let drive = temp("search-drive");
        // a LarpCity two folders down, one as larp's Linux scripts keep it, a Leila, and what must not be found:
        // a build of this PlayVice, another PlayVice's, one too deep, one in a hidden folder
        file(drive.join("Games").join("LarpCity 1.3.0").join("bin").join("larp.exe"));
        file(drive.join("linux").join("bin").join("larp.exe"));
        file(drive.join("linux").join("Larp").join("data").join("7952987A").join("saves").join("s.bin"));
        file(drive.join("Leila").join("engine").join("leila.exe"));
        file(root.join("layers").join("cnf-130").join("bin").join("larp.exe"));
        file(drive.join("Other").join("PlayVice.exe"));
        file(drive.join("Other").join("layers").join("bin").join("larp.exe"));
        file(drive.join("a").join("b").join("c").join("bin").join("larp.exe"));
        file(drive.join(".cache").join("x").join("bin").join("larp.exe"));
        let found = search_in(&[(drive.clone(), 2), (root.clone(), 3)], &root);
        let mut roots: Vec<&Path> = found.iter().map(|a| a.root.as_path()).collect();
        roots.sort();
        assert_eq!(roots, [drive.join("Games").join("LarpCity 1.3.0"), drive.join("Leila"), drive.join("linux")]);
        assert!(found.iter().all(|a| a.found));
        let linux = found.iter().find(|a| a.root.ends_with("linux")).unwrap();
        assert_eq!(linux.home(), drive.join("linux").join("Larp"));
        assert_eq!(found.iter().find(|a| a.kind == Kind::Leila).unwrap().home(), drive.join("Leila"));
        // the other PlayVice's folder is known as one, and so is one that only has data beside its program
        file(drive.join("Old").join("PlayVice.exe"));
        file(drive.join("Old").join("data").join("play.cfg"));
        let mut others = walk(&[(drive.clone(), 2), (root.clone(), 3)], &root).1;
        others.sort();
        assert_eq!(others, [drive.join("Old"), drive.join("Other")]);

        // taken into the list once: both LarpCity folders, and the Leila while none is known
        assert_eq!(take_in(&root, &found, &[]).len(), 3);
        let all = listed(&root, None);
        assert_eq!(all.len(), 3);
        assert!(take_in(&root, &found, &all).is_empty());
        // one the player took out stays out
        forget(&root, linux).unwrap();
        let all = listed(&root, None);
        assert_eq!(all.len(), 2);
        assert!(take_in(&root, &found, &all).is_empty());
        assert_eq!(listed(&root, None).len(), 2);
        // a second Leila is not taken in
        let other = temp("search-other");
        file(other.join("Leila").join("engine").join("leila.exe"));
        assert!(take_in(&root, &search_in(&[(other.clone(), 1)], &root), &all).is_empty());
        for d in [root, drive, other] {
            std::fs::remove_dir_all(d).unwrap();
        }
    }

    #[test]
    fn installs_are_recognised_listed_and_forgotten_and_never_touched() {
        let root = temp("root");
        let stock = temp("stock").join("Larp");
        file(stock.join("bin").join("larp.exe"));
        file(stock.join("data").join("7952987A").join("saves").join("slot").join("s.bin"));
        let leila = temp("local").join("Leila");
        file(leila.join("engine").join("leila.exe"));
        // the folder itself, the one that holds it, its bin: all the same install
        assert_eq!(recognise(&stock), Some((Kind::Larp, stock.clone())));
        assert_eq!(recognise(stock.parent().unwrap()), Some((Kind::Larp, stock.clone())));
        assert_eq!(recognise(&stock.join("bin")), Some((Kind::Larp, stock.clone())));
        assert_eq!(recognise(&root), None);
        assert_eq!(leila_found(None, leila.parent()), Some(leila.clone()));
        assert_eq!(leila_found(None, Some(&root)), None);

        let found = listed(&root, Some(leila.clone()));
        assert_eq!(found.len(), 1);
        let id = add(&root, stock.parent().unwrap(), &found).unwrap();
        let all = listed(&root, Some(leila.clone()));
        assert_eq!(all.len(), 2);
        assert!(id.starts_with("own-larp-") && id.ends_with("-s") && is(&id));
        // adding it again changes nothing; one of PlayVice's own builds is refused
        assert_eq!(add(&root, &stock, &all).unwrap(), id);
        assert_eq!(std::fs::read_to_string(list_file(&root)).unwrap().lines().count(), 1);
        file(root.join("layers").join("cnf-130").join("bin").join("larp.exe"));
        assert!(add(&root, &root.join("layers").join("cnf-130"), &all).is_err());

        let cards = cards(&all);
        let labels: Vec<&str> = cards.iter().map(|c| c.label).collect();
        // LarpCity gets cards of its own; Leila's install is the one Leila's cards use
        assert_eq!(labels, ["LarpCity, your install, Series S", "LarpCity, your install, Series X"]);
        // a card's file, joined to layers/, is the install's program
        assert_eq!(root.join("layers").join(cards[0].file), stock.join("bin").join("larp.exe"));
        assert_eq!(of(&all, &id).map(|a| a.kind), Some(Kind::Larp));
        assert_eq!(
            (of(&all, "leila-s").map(|a| a.kind), of(&all, "leila-x").map(|a| &a.root)),
            (Some(Kind::Leila), Some(&leila))
        );
        assert_eq!(of(&all, "cnf-130-s"), None);

        forget(&root, &all[1]).unwrap();
        assert_eq!(listed(&root, None).len(), 0);
        assert!(stock.join("data").join("7952987A").join("saves").join("slot").join("s.bin").is_file());
        for d in [root, stock.parent().unwrap().to_path_buf(), leila.parent().unwrap().to_path_buf()] {
            let _ = std::fs::remove_dir_all(d);
        }
    }
}
