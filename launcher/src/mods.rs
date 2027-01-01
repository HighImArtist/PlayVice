//! Mods (Settings, Mods). One folder for every build: `data/mods`, with the `.dll` and `.asi` files that LarpCity,
//! Leila and Vodka load by themselves before the game starts, and what belongs to them. No build finds it by itself:
//! Vodka is told of it in a variable, the others get a link where they look (`ready`). It is outside `layers/`, so
//! a new version of a build keeps it. A mod that is off has `.disabled` behind its name, as Vodka's launcher does it.
//!
//! VISE is another loader, by its makers' own way: files beside a build's program. Its switch, plugins, scripts and
//! packages are managed here too; a build that is made anew gets it back (`keep`, `restore`).
//!
//! PlayVice never loads a mod itself, and gets none from the network: files are added by the player.

use crate::installs::{Json, json};
use crate::system::Os;
use crate::unzip::{self, Entry};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

pub fn dir(root: &Path) -> PathBuf {
    root.join("data").join("mods")
}

/// A mod file, or one of VISE's plugins, scripts or packages.
#[derive(Clone, Debug, PartialEq)]
pub struct Mod {
    /// The name it is loaded by, without the `.disabled` of one that is off.
    pub name: String,
    pub path: PathBuf,
    pub on: bool,
    pub size: u64,
    /// The same name is there twice, on and off: which one is meant cannot be known.
    pub twice: bool,
    /// An `.asi` beside ViceHook, which loads it in the place of the build.
    pub hosted: bool,
}

fn ext(name: &str) -> String {
    Path::new(name).extension().map(|e| e.to_string_lossy().to_ascii_lowercase()).unwrap_or_default()
}

fn native(name: &str) -> bool {
    matches!(ext(name).as_str(), "dll" | "asi")
}

/// The name without the mark of a mod that is off, and whether it is on.
fn marked(name: &str) -> (&str, bool) {
    match name.rsplit_once('.') {
        Some((base, end)) if end.eq_ignore_ascii_case("disabled") || end.eq_ignore_ascii_case("off") => (base, false),
        _ => (name, true),
    }
}

/// A name for a file or a folder that Windows takes, and that stays where it is put.
fn safe(name: &str) -> bool {
    let stem = name.split('.').next().unwrap_or("").trim_end().to_ascii_uppercase();
    let device = matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || stem.len() == 4 && (stem.starts_with("COM") || stem.starts_with("LPT"));
    !name.is_empty()
        && !device
        && !name.ends_with(['.', ' '])
        && !name.contains(['/', '\\', ':', '*', '?', '"', '<', '>', '|'])
        && !name.chars().any(char::is_control)
}

/// Files of a build, of Windows or of another loader: as a mod they would take the place of the real one.
fn runtime(name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    matches!(
        n.as_str(),
        "sdl3.dll"
            | "vise_core.dll"
            | "xinput1_4.dll"
            | "winmm.dll"
            | "version.dll"
            | "dinput8.dll"
            | "dxgi.dll"
            | "d3d11.dll"
            | "d3d12.dll"
            | "d3d12core.dll"
            | "d3dcompiler_47.dll"
            | "mfgunlocker.dll"
            | "kernel32.dll"
            | "ntdll.dll"
            | "user32.dll"
    ) || ["nvngx_dlss", "libxess", "sl.", "amd_fidelityfx_"].iter().any(|p| n.starts_with(p) && n.ends_with(".dll"))
}

/// The files of a folder that `fits` takes, on and off; `parked` also looks in its `.disabled` folder, where VISE's
/// are put when they are off.
fn scan(dir: &Path, parked: bool, fits: impl Fn(&Path, &str) -> bool) -> Vec<Mod> {
    let mut out: Vec<Mod> = Vec::new();
    for (folder, off) in [(dir.to_path_buf(), false), (dir.join(".disabled"), true)] {
        if off && !parked {
            break;
        }
        for e in std::fs::read_dir(&folder).into_iter().flatten().flatten() {
            let Ok(file) = e.file_name().into_string() else { continue };
            let (name, on) = marked(&file);
            let path = e.path();
            if safe(name) && fits(&path, name) {
                let size = std::fs::metadata(&path).map(|m| if m.is_file() { m.len() } else { 0 }).unwrap_or(0);
                out.push(Mod { name: name.into(), path, on: on && !off, size, twice: false, hosted: false });
            }
        }
    }
    let mut count: HashMap<String, usize> = HashMap::new();
    for m in &out {
        *count.entry(m.name.to_lowercase()).or_default() += 1;
    }
    for m in &mut out {
        m.twice = count[&m.name.to_lowercase()] > 1;
    }
    out.sort_by_key(|m| m.name.to_lowercase());
    out
}

/// The mods of a folder, by name.
pub fn list(dir: &Path) -> Vec<Mod> {
    let mut v = scan(dir, false, |p, name| native(name) && p.is_file());
    let host = v.iter().any(|m| m.on && m.name.eq_ignore_ascii_case("ViceHook.dll"));
    for m in &mut v {
        m.hosted = host && m.on && ext(&m.name) == "asi";
    }
    v
}

/// The script mods in the folder (`scripts/<mod>`, which ViceHook's own menu runs and switches).
pub fn scripts(dir: &Path) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(dir.join("scripts"))
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| ["main.lua", "main.luau", "main.js", "manifest.ini"].iter().any(|f| e.path().join(f).is_file()))
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    v.sort_by_key(|n| n.to_lowercase());
    v
}

fn put(from: &Path, to: &Path) -> Result<(), String> {
    if std::fs::symlink_metadata(to).is_ok() {
        return Err(format!("{} is there already", to.display()));
    }
    if let Some(p) = to.parent() {
        std::fs::create_dir_all(p).map_err(|e| format!("{}: {e}", p.display()))?;
    }
    std::fs::rename(from, to).map_err(|e| format!("{}: {e}", from.display()))
}

/// Switches a mod of the folder on or off.
pub fn switch(m: &Mod, on: bool) -> Result<(), String> {
    if m.twice {
        return Err(format!("{} is in the folder twice, on and off: take one of the two away first", m.name));
    }
    let folder = m.path.parent().ok_or("no folder")?;
    put(&m.path, &folder.join(if on { m.name.clone() } else { format!("{}.disabled", m.name) }))
}

// ------------------------------------------------------------------------------------------------ At a start

/// Whether the folder has a mod that is on.
pub fn any(dir: &Path) -> bool {
    list(dir).iter().any(|m| m.on)
}

/// What a start needs besides its variables: the place where LarpCity and Leila look for mods, as a link to the
/// folder. On Linux beside the build (`<build>/mods`); on Windows in the AppData folder PlayVice gives the card
/// (`larp\mods` in it), because there the build scripts' own cleaning up could follow a link beside the build.
/// A folder that is there already is the player's own: it stays, and the build loads it as it always did.
pub fn ready(os: Os, root: &Path, id: &str, folder: &str) -> Result<(), String> {
    let mods = dir(root);
    // Vodka and Suspect get it in a variable (layers.rs)
    if id.starts_with("cnf-vodka") || id.starts_with("cnf-suspect") || !any(&mods) {
        return Ok(());
    }
    let build = root.join("layers").join(folder);
    let places = if os == Os::Linux {
        vec![build.join("mods"), build.join("bin").join("mods")]
    } else {
        let name = if id.starts_with("leila") { "leila" } else { "larp" };
        vec![root.join("data").join(id).join("appdata").join(name).join("mods")]
    };
    let real = std::fs::canonicalize(&mods).map_err(|e| format!("{}: {e}", mods.display()))?;
    let mut own = None;
    for at in &places {
        match std::fs::symlink_metadata(at) {
            Ok(m) if m.file_type().is_symlink() => {
                if std::fs::canonicalize(at).is_ok_and(|p| p == real) {
                    return Ok(());
                }
                // from before PlayVice's files were moved
                unlink(at).map_err(|e| format!("{}: {e}", at.display()))?;
            }
            // an empty folder makes room
            Ok(_) if std::fs::remove_dir(at).is_err() => {
                own = Some(at);
                continue;
            }
            _ => {}
        }
        if let Some(p) = at.parent() {
            std::fs::create_dir_all(p).map_err(|e| format!("{}: {e}", p.display()))?;
        }
        link(&real, at).map_err(|e| format!("{}: {e}", at.display()))?;
        return match std::fs::canonicalize(at) {
            Ok(p) if p == real => Ok(()),
            _ => Err(format!("{} could not be made", at.display())),
        };
    }
    Err(format!(
        "{} is a folder of its own; its mods are loaded, the ones of Settings, Mods are not",
        own.map(|p| p.display().to_string()).unwrap_or_default()
    ))
}

#[cfg(unix)]
fn link(to: &Path, at: &Path) -> std::io::Result<()> {
    std::os::unix::fs::symlink(to, at)
}

/// A junction, which needs no administrator (a symbolic link does).
#[cfg(windows)]
fn link(to: &Path, at: &Path) -> std::io::Result<()> {
    use std::os::windows::process::CommandExt;
    let plain = |p: &Path| p.display().to_string().trim_start_matches(r"\\?\").to_string();
    let done = std::process::Command::new("cmd.exe")
        .raw_arg(format!("/d /s /c \"mklink /J \"{}\" \"{}\"\"", plain(at), plain(to)))
        .creation_flags(0x0800_0000)
        .output()?;
    if done.status.success() { Ok(()) } else { Err(std::io::Error::other("Windows did not make the link")) }
}

fn unlink(at: &Path) -> std::io::Result<()> {
    if cfg!(windows) { std::fs::remove_dir(at) } else { std::fs::remove_file(at) }
}

/// Windows: takes the links away, before PlayVice's files are moved (a move stops at a link). A start makes them again.
pub fn unlink_all(root: &Path) {
    for card in std::fs::read_dir(root.join("data")).into_iter().flatten().flatten() {
        for name in ["larp", "leila"] {
            let at = card.path().join("appdata").join(name).join("mods");
            if std::fs::symlink_metadata(&at).is_ok_and(|m| m.file_type().is_symlink()) {
                let _ = unlink(&at);
            }
        }
    }
}

/// What a build said of a mod at its last start.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Said {
    Loaded,
    /// The error Windows gave.
    Failed(u32),
}

/// What the log of a start says of the mods (not of those it left to ViceHook: whether they came in is in
/// ViceHook's own log), by name without its ending, in small letters.
pub fn said(log: &str) -> HashMap<String, Said> {
    let mut out = HashMap::new();
    for l in log.lines() {
        let Some(l) = l.trim().strip_prefix("Mod ") else { continue };
        if let Some((name, rest)) = l.split_once(" did not load (Windows error ") {
            if let Ok(code) = rest.split(')').next().unwrap_or("").parse() {
                out.insert(name.to_lowercase(), Said::Failed(code));
            }
        } else if let Some((name, _)) = l.split_once(" loaded (") {
            out.insert(name.to_lowercase(), Said::Loaded);
        }
    }
    out
}

// ------------------------------------------------------------------------------------------------ Adding

/// What a package turned out to be: files with their place under the mods folder, or under a build's `bin`.
#[derive(Debug)]
enum Pack {
    Native(Vec<Entry>),
    Vise(Vec<Entry>),
    /// A package for VISE, by its id.
    Package(String, Vec<Entry>),
}

/// The entries under `prefix`, without it.
fn under(entries: &[Entry], prefix: &str) -> Vec<Entry> {
    entries
        .iter()
        .filter_map(|e| {
            let head = e.name.get(..prefix.len())?;
            (head.eq_ignore_ascii_case(prefix) && e.name.len() > prefix.len())
                .then(|| Entry { name: e.name[prefix.len()..].to_string(), bytes: e.bytes.clone() })
        })
        .collect()
}

/// Sorts out a mod's zip as mod makers pack them: a `mods` folder with all of it; `.dll` and `.asi` files in some
/// folder (`bin`, or none); only script mods; VISE's own bundle; a package for VISE. What is an installer, a
/// document or source code is left out.
fn sort_out(mut entries: Vec<Entry>) -> Result<Pack, String> {
    for e in &mut entries {
        e.name = e.name.replace('\\', "/");
    }
    entries.retain(|e| !e.is_dir());
    if let Some(e) = entries.iter().find(|e| !e.name.split('/').all(safe)) {
        return Err(format!("a name in it is not safe to unpack ({})", e.name.chars().take(80).collect::<String>()));
    }
    // one folder around everything
    if let Some(top) = entries.first().and_then(|e| e.name.split_once('/')).map(|(t, _)| format!("{t}/")) {
        let known = ["mods/", "bin/", "scripts/", "plugins/", "packages/"].contains(&top.to_ascii_lowercase().as_str());
        if !known && entries.iter().all(|e| e.name.starts_with(&top)) {
            entries = under(&entries, &top);
        }
    }
    let has = |name: &str| entries.iter().find(|e| e.name.eq_ignore_ascii_case(name));
    if has("vise-bundle.json").is_some() && has("vise_core.dll").is_some() && has("xinput1_4.dll").is_some() {
        let ours = |n: &str| {
            let n = n.to_ascii_lowercase();
            VISE_FILES.contains(&n.as_str()) || ["profiles/", "plugins/", "scripts/", "mods/"].iter().any(|d| n.starts_with(d))
        };
        entries.retain(|e| ours(&e.name));
        return Ok(Pack::Vise(entries));
    }
    if entries.iter().any(|e| {
        e.name.to_ascii_lowercase().ends_with("vise_core.dll") || e.name.to_ascii_lowercase().ends_with("libvise_core.so")
    }) {
        return Err(
            "it is one of VISE's downloads, but not the one for here: take VISE-Runner-Bundle-...-windows-x64.zip (on Linux too)"
                .into(),
        );
    }
    if let Some(e) = has("vise.mod.json") {
        let id = json(&String::from_utf8_lossy(&e.bytes))
            .and_then(|j| j.get("id").and_then(Json::text).map(str::to_string))
            .filter(|id| safe(id) && !id.starts_with('.'));
        return Ok(Pack::Package(id.ok_or("its vise.mod.json names no id")?, entries));
    }
    let folder_of = |e: &Entry| e.name.rsplit_once('/').map(|(d, _)| format!("{d}/")).unwrap_or_default();
    let is_mod = |e: &Entry| native(&e.name) && !runtime(e.name.rsplit('/').next().unwrap_or(""));
    let mut files = under(&entries, "mods/");
    if !files.iter().any(|e| is_mod(e) || e.name.to_ascii_lowercase().starts_with("scripts/")) {
        files = Vec::new();
        // the folder nearest to the top that has a mod in it
        let home = entries.iter().filter(|e| is_mod(e)).map(folder_of).min_by_key(|d| d.matches('/').count());
        if let Some(home) = home {
            let here = under(&entries, &home);
            let stems: HashSet<String> = here
                .iter()
                .filter(|e| !e.name.contains('/') && is_mod(e))
                .map(|e| marked(&e.name).0.rsplit_once('.').map_or("", |(s, _)| s).to_lowercase())
                .collect();
            // with it: settings beside it, and the folders that go by its name
            files.extend(here.into_iter().filter(|e| match e.name.split_once('/') {
                None => is_mod(e) || matches!(ext(&e.name).as_str(), "ini" | "json" | "toml" | "cfg"),
                Some((d, _)) => stems.contains(&d.to_lowercase()),
            }));
        }
        files.extend(
            under(&entries, "scripts/")
                .into_iter()
                .filter(|e| e.name.contains('/'))
                .map(|e| Entry { name: format!("scripts/{}", e.name), bytes: e.bytes }),
        );
    }
    files.retain(|e| {
        !runtime(e.name.rsplit('/').next().unwrap_or(""))
            && !matches!(ext(&e.name).as_str(), "exe" | "bat" | "cmd" | "ps1" | "sh" | "msi" | "vbs" | "lnk")
    });
    if !files.iter().any(|e| native(&e.name) || e.name.to_ascii_lowercase().starts_with("scripts/")) {
        let setup = entries.iter().any(|e| ext(&e.name) == "exe");
        return Err(if setup { "it holds an installer and no mod files: PlayVice does not run installers. Look on its page for a download with the .dll or .asi in it" } else { "there is no .dll or .asi file and no script mod in it" }.into());
    }
    Ok(Pack::Native(files))
}

/// A program file's own version, from its version resource (VS_FIXEDFILEINFO).
fn version(b: &[u8]) -> Option<u64> {
    let at = b.windows(8).position(|w| w == [0xBD, 0x04, 0xEF, 0xFE, 0, 0, 1, 0])?;
    let u = |o: usize| b.get(at + o..at + o + 4).map(|x| u32::from_le_bytes(x.try_into().unwrap()) as u64);
    Some(u(8)? << 32 | u(12)?)
}

/// Writes files under `to`. One that is there and differs is kept in `old` first; a settings file that is there
/// stays as it is, and so does a newer ViceHook. Gives how many were written.
fn write(files: &[Entry], to: &Path, old: &Path, place: impl Fn(&str) -> PathBuf) -> Result<usize, String> {
    let mut n = 0;
    for f in files {
        let at = place(&f.name);
        let there = std::fs::read(&at).ok();
        if let Some(there) = &there {
            let kept = matches!(ext(&f.name).as_str(), "ini" | "cfg" | "toml")
                || f.name.to_ascii_lowercase().ends_with("-settings.json");
            let newer = f.name.to_ascii_lowercase().ends_with("vicehook.dll") && version(there) > version(&f.bytes);
            if *there == f.bytes || kept || newer {
                continue;
            }
            let away = old.join(at.strip_prefix(to).unwrap_or(Path::new(&f.name)));
            put(&at, &away)?;
        }
        if let Some(p) = at.parent() {
            std::fs::create_dir_all(p).map_err(|e| format!("{}: {e}", p.display()))?;
        }
        std::fs::write(&at, &f.bytes).map_err(|e| format!("{}: {e}", at.display()))?;
        n += 1;
    }
    Ok(n)
}

/// Adds a `.zip`, a `.dll` or an `.asi` the player picked: to the mods folder, or, for VISE and its packages, beside
/// the chosen build's program (`bin`; None for a card that has none yet). What is replaced goes to `old`.
/// Gives what was done.
pub fn add(file: &Path, dir: &Path, bin: Option<&Path>, old: &Path) -> Result<String, String> {
    let name = file.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let pack =
        match ext(&name).as_str() {
            "zip" => sort_out(unzip::read(file, 20_000, 512 << 20)?)?,
            "dll" | "asi" if runtime(&name) => return Err(
                "that is a file of a build, of Windows or of a loader, not a mod: here it would take the place of the real one"
                    .into(),
            ),
            "dll" | "asi" if safe(&name) => {
                Pack::Native(vec![Entry { name: name.clone(), bytes: std::fs::read(file).map_err(|e| e.to_string())? }])
            }
            _ => return Err("a mod is a .zip, a .dll or an .asi file".into()),
        };
    let build = || {
        bin.filter(|b| b.is_dir())
            .ok_or("VISE goes beside a build's program, and this build is not on the PC yet: press Play once first")
    };
    match pack {
        Pack::Native(files) => {
            // one that is off stays off
            let there = list(dir);
            let n = write(&files, dir, old, |f| match there.iter().find(|m| m.name.eq_ignore_ascii_case(f)) {
                Some(m) => m.path.clone(),
                None => dir.join(f),
            })?;
            let mut names: Vec<String> =
                files.iter().filter(|f| !f.name.contains('/') && native(&f.name)).map(|f| f.name.clone()).collect();
            let mut mods: Vec<String> = files
                .iter()
                .filter_map(|f| f.name.strip_prefix("scripts/")?.split_once('/').map(|(m, _)| format!("the script mod {m}")))
                .collect();
            mods.dedup();
            names.extend(mods);
            Ok(if n == 0 {
                format!("In the mods folder already: {}.", names.join(", "))
            } else {
                format!("Added: {}.", names.join(", "))
            })
        }
        Pack::Vise(files) => {
            let bin = build()?;
            let off = bin.join(PROXY_OFF).is_file();
            if let Some(p) = std::fs::read(bin.join(PROXY)).ok().filter(|b| !vises(b)) {
                return Err(format!(
                    "another mod's {PROXY} ({} KB) is beside this build's program; take it away first",
                    p.len() / 1024
                ));
            }
            write(&files, bin, old, |f| {
                if f.eq_ignore_ascii_case(PROXY) && off {
                    return bin.join(PROXY_OFF);
                }
                // a plugin the player switched off stays off
                let at = bin.join(f);
                let parked = at.parent().map(|p| p.join(".disabled").join(at.file_name().unwrap_or_default()));
                parked.filter(|p| p.is_file()).unwrap_or(at)
            })?;
            Ok(format!("VISE {} added to this build.", vise(bin).map(|v| v.version).unwrap_or_default()).replace("  ", " "))
        }
        Pack::Package(id, files) => {
            let bin = build()?;
            let v = vise(bin).ok_or("it is a package for VISE, which this build does not have: add VISE first")?;
            if !v.packages_too {
                return Err("this build's VISE is too old for packages: add a newer VISE first".into());
            }
            let packages = bin.join("packages");
            let parked = packages.join(".disabled").join(&id);
            let to = if parked.is_dir() { parked } else { packages.join(&id) };
            write(&files, bin, old, |f| to.join(f))?;
            Ok(format!("Added: {id}, for VISE."))
        }
    }
}

// ------------------------------------------------------------------------------------------------ VISE

const PROXY: &str = "xinput1_4.dll";
const PROXY_OFF: &str = "xinput1_4.dll.off";
/// VISE's files beside a build's program, as its bundle has them.
const VISE_FILES: [&str; 5] = [PROXY, "vise_core.dll", "vise-bundle.json", "vise.ini", "vicehook.dll"];
/// Everything of it there, with what the player put in: what a new version of the build has to get back.
const VISE_ALL: [&str; 11] = [
    PROXY,
    PROXY_OFF,
    "vise_core.dll",
    "vise-bundle.json",
    "vise.ini",
    "ViceHook.dll",
    "profiles",
    "plugins",
    "scripts",
    "packages",
    "mods",
];

/// VISE's own xinput1_4.dll, by the function of its core that it looks up (another loader uses that file name too).
fn vises(bytes: &[u8]) -> bool {
    let name = b"vise_core_bootstrap\0";
    bytes.starts_with(b"MZ") && bytes.windows(name.len()).any(|w| w == name)
}

pub struct Vise {
    pub version: String,
    pub on: bool,
    /// Its loader is there and is VISE's: it can be switched.
    pub whole: bool,
    pub packages_too: bool,
    /// Plugins, scripts and packages.
    pub parts: [(&'static str, Vec<Mod>); 3],
}

/// The VISE beside a build's program, if it has one.
pub fn vise(bin: &Path) -> Option<Vise> {
    if !bin.join("vise_core.dll").is_file() {
        return None;
    }
    let bundle = std::fs::read_to_string(bin.join("vise-bundle.json")).unwrap_or_default();
    let version = json(&bundle).and_then(|j| j.get("version").and_then(Json::text).map(str::to_string)).unwrap_or_default();
    // the folders vise.ini names, when they are plain names here
    let ini = std::fs::read_to_string(bin.join("vise.ini")).unwrap_or_default();
    let named = |key: &str, usual: &str| {
        let v = ini
            .trim_start_matches('\u{feff}')
            .lines()
            .filter_map(|l| l.split([';', '#']).next()?.split_once('='))
            .filter(|(k, _)| k.trim().eq_ignore_ascii_case(key))
            .map(|(_, v)| v.trim().to_string())
            .next_back();
        bin.join(v.filter(|v| safe(v)).unwrap_or_else(|| usual.into()))
    };
    let (on, off) = (std::fs::read(bin.join(PROXY)).ok(), std::fs::read(bin.join(PROXY_OFF)).ok());
    Some(Vise {
        version,
        on: on.as_deref().is_some_and(vises),
        whole: match (&on, &off) {
            (Some(b), None) | (None, Some(b)) => vises(b),
            _ => false,
        },
        packages_too: bundle.contains("\"packages\""),
        parts: [
            ("PLUGINS", scan(&named("plugins_dir", "plugins"), true, |p, n| ext(n) == "asi" && p.is_file())),
            ("SCRIPTS", scan(&named("scripts_dir", "scripts"), true, |p, n| ext(n) == "luau" && p.is_file())),
            ("PACKAGES", scan(&bin.join("packages"), true, |p, _| p.join("vise.mod.json").is_file())),
        ],
    })
}

/// Whether a start of this build loads VISE.
pub fn vise_on(bin: &Path) -> bool {
    bin.join("vise_core.dll").is_file() && std::fs::read(bin.join(PROXY)).is_ok_and(|b| vises(&b))
}

pub fn vise_switch(bin: &Path, on: bool) -> Result<(), String> {
    let (from, to) = if on { (PROXY_OFF, PROXY) } else { (PROXY, PROXY_OFF) };
    put(&bin.join(from), &bin.join(to))
}

/// Switches a plugin, a script or a package of VISE: off is its folder's `.disabled`, as VISE has it.
pub fn part_switch(m: &Mod, on: bool) -> Result<(), String> {
    if m.twice {
        return Err(format!("{} is there twice, on and off: take one of the two away first", m.name));
    }
    let mut folder = m.path.parent().ok_or("no folder")?;
    if folder.file_name().is_some_and(|n| n == ".disabled") {
        folder = folder.parent().ok_or("no folder")?;
    }
    put(&m.path, &if on { folder.join(&m.name) } else { folder.join(".disabled").join(&m.name) })
}

/// A tree at a second place: the same files where the disk can do that, else a copy.
fn twin(from: &Path, to: &Path) -> std::io::Result<()> {
    if from.is_dir() {
        std::fs::create_dir_all(to)?;
        for e in std::fs::read_dir(from)? {
            let e = e?;
            twin(&e.path(), &to.join(e.file_name()))?;
        }
        return Ok(());
    }
    std::fs::hard_link(from, to).or_else(|_| std::fs::copy(from, to).map(|_| ()))
}

fn kept(root: &Path, folder: &str) -> PathBuf {
    root.join("data").join(folder).join("vise-kept")
}

/// Before a build is made anew or uninstalled, which deletes its folder: its VISE is kept with the saves.
pub fn keep(root: &Path, folder: &str) -> Result<(), String> {
    let bin = root.join("layers").join(folder).join("bin");
    if !bin.join("vise_core.dll").is_file() {
        return Ok(());
    }
    let to = kept(root, folder);
    let part = to.with_extension("part");
    let run = || -> std::io::Result<()> {
        let _ = std::fs::remove_dir_all(&part);
        std::fs::create_dir_all(&part)?;
        for name in VISE_ALL {
            if bin.join(name).exists() {
                twin(&bin.join(name), &part.join(name))?;
            }
        }
        let _ = std::fs::remove_dir_all(&to);
        std::fs::rename(&part, &to)
    };
    run().map_err(|e| format!("this build's VISE could not be kept ({e}), so nothing was changed"))
}

/// Puts back what `keep` kept, when the build is there without it. Gives whether it did.
pub fn restore(root: &Path, folder: &str) -> Result<bool, String> {
    let (from, bin) = (kept(root, folder), root.join("layers").join(folder).join("bin"));
    if !from.is_dir() || !bin.is_dir() {
        return Ok(false);
    }
    let lost = !bin.join("vise_core.dll").is_file();
    let run = || -> std::io::Result<()> {
        if lost {
            // its core last: without it this is not done
            for name in VISE_ALL.into_iter().filter(|n| *n != "vise_core.dll").chain(["vise_core.dll"]) {
                if from.join(name).exists() && !bin.join(name).exists() {
                    twin(&from.join(name), &bin.join(name))?;
                }
            }
        }
        std::fs::remove_dir_all(&from)
    };
    run().map(|()| lost).map_err(|e| format!("VISE could not be put back into this build: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("playvice-mods-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn file(at: &Path, text: &[u8]) {
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(at, text).unwrap();
    }

    fn zip(at: &Path, entries: &[(&str, &[u8])]) {
        file(at, &unzip::pack(&entries.iter().map(|(n, b)| (*n, *b, true)).collect::<Vec<_>>()));
    }

    const LOADER: &[u8] = b"MZ....vise_core_bootstrap\0....";

    fn names(d: &Path) -> Vec<(String, bool)> {
        list(d).into_iter().map(|m| (m.name, m.on)).collect()
    }

    #[test]
    fn a_mod_goes_off_and_on() {
        let d = temp("switch");
        for f in ["B.dll", "a.ASI", "c.dll.off", "notes.txt", "ViceHook.dll"] {
            file(&d.join(f), b"x");
        }
        assert_eq!(
            names(&d),
            [("a.ASI".into(), true), ("B.dll".into(), true), ("c.dll".into(), false), ("ViceHook.dll".into(), true)]
        );
        let l = list(&d);
        assert!(l[0].hosted && !l[1].hosted && any(&d));
        switch(&l[0], false).unwrap();
        switch(&l[2], true).unwrap();
        assert!(d.join("a.ASI.disabled").is_file() && d.join("c.dll").is_file());
        // on and off at once: neither is touched
        file(&d.join("B.dll.disabled"), b"y");
        let l = list(&d);
        assert!(l.iter().filter(|m| m.name == "B.dll").all(|m| m.twice && switch(m, !m.on).is_err()));
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn packages_as_their_makers_pack_them() {
        let d = temp("add");
        let (mods, old, z) = (d.join("mods"), d.join("old"), d.join("m.zip"));
        let add = |bin: Option<&Path>| add(&z, &mods, bin, &old);
        // a mods folder, with a loader for builds that need one, and installers
        zip(
            &z,
            &[
                ("bin/xinput1_4.dll", b"L"),
                ("install.bat", b"i"),
                ("mods/Menu.asi", b"1"),
                ("mods/ViceHook.dll", b"h"),
                ("mods/Menu/items.txt", b"t"),
                ("mods/run.exe", b"e"),
            ],
        );
        assert_eq!(add(None).unwrap(), "Added: Menu.asi, ViceHook.dll.");
        assert!(mods.join("Menu/items.txt").is_file() && !mods.join("xinput1_4.dll").exists() && !mods.join("run.exe").exists());
        assert!(add(None).unwrap().contains("already"));
        // a newer one while it is off stays off, and the older one is kept
        switch(&list(&mods)[0], false).unwrap();
        zip(&z, &[("Menu-2/mods/Menu.asi", b"2"), ("Menu-2/README.md", b"r")]);
        add(None).unwrap();
        assert_eq!(std::fs::read(mods.join("Menu.asi.disabled")).unwrap(), b"2");
        assert_eq!(std::fs::read(old.join("Menu.asi.disabled")).unwrap(), b"1");
        // files in bin, with an SDK beside them
        zip(&z, &[("bin/Hook.asi", b"1"), ("lua.exe", b"e"), ("SDK/x/deep.dll", b"d"), ("templates/a.ini", b"i")]);
        assert_eq!(add(None).unwrap(), "Added: Hook.asi.");
        assert!(!mods.join("deep.dll").exists());
        // no folder, with its settings, which stay when they are there
        zip(&z, &[("Solo.dll", b"1"), ("solo.ini", b"new"), ("Solo/data.bin", b"d"), ("docs/x.md", b"d")]);
        file(&mods.join("solo.ini"), b"mine");
        add(None).unwrap();
        assert!(
            std::fs::read(mods.join("solo.ini")).unwrap() == b"mine"
                && mods.join("Solo/data.bin").is_file()
                && !mods.join("docs").exists()
        );
        // a script mod
        zip(&z, &[("scripts/garage/main.lua", b"1"), ("scripts/garage/manifest.ini", b"1")]);
        assert_eq!(add(None).unwrap(), "Added: the script mod garage.");
        assert_eq!(scripts(&mods), ["garage"]);
        // nothing to add, or nothing safe
        for (entries, why) in [
            (vec![("Setup.exe", b"e" as &[u8])], "installer"),
            (vec![("readme.md", b"e" as &[u8])], "no .dll"),
            (vec![("mods/../../x.dll", b"e" as &[u8])], "not safe"),
            (vec![("/x.dll", b"e" as &[u8])], "not safe"),
            (vec![("C:/x.dll", b"e" as &[u8])], "not safe"),
            (vec![("winmm.dll", b"e" as &[u8])], "no .dll"),
            (vec![("V/libvise_core.so", b"e" as &[u8])], "VISE"),
        ] {
            zip(&z, &entries);
            let e = add(None).unwrap_err();
            assert!(e.contains(why), "{e}");
        }
        file(&d.join("xinput1_4.dll"), b"x");
        assert!(super::add(&d.join("xinput1_4.dll"), &mods, None, &old).is_err());
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn vise_is_added_switched_and_survives_a_new_build() {
        let d = temp("vise");
        let bin = d.join("layers/cnf-vodka/bin");
        let (mods, old, z) = (d.join("mods"), d.join("old"), d.join("v.zip"));
        let bundle: &[(&str, &[u8])] = &[
            ("V-1/xinput1_4.dll", LOADER),
            ("V-1/vise_core.dll", b"core1"),
            ("V-1/vise-bundle.json", br#"{"version":"1.2","features":["packages"]}"#),
            ("V-1/vise.ini", b"plugins_dir = plugins ; here\n"),
            ("V-1/plugins/menu.asi", b"1"),
            ("V-1/plugins/luau.asi", b"1"),
            ("V-1/scripts/a.luau", b"1"),
            ("V-1/tools/x.exe", b"1"),
            ("V-1/optional/kerosene.zip", b"1"),
        ];
        zip(&z, bundle);
        assert!(add(&z, &mods, Some(&bin), &old).unwrap_err().contains("not on the PC yet"));
        std::fs::create_dir_all(&bin).unwrap();
        // another loader's file of that name is not replaced
        file(&bin.join(PROXY), b"MZ other");
        assert!(add(&z, &mods, Some(&bin), &old).unwrap_err().contains("another mod's"));
        std::fs::remove_file(bin.join(PROXY)).unwrap();
        assert_eq!(add(&z, &mods, Some(&bin), &old).unwrap(), "VISE 1.2 added to this build.");
        let v = vise(&bin).unwrap();
        assert!(
            v.on && v.whole && v.packages_too && vise_on(&bin) && !bin.join("tools").exists() && !bin.join("optional").exists()
        );
        assert_eq!(v.parts.iter().map(|(_, p)| p.len()).collect::<Vec<_>>(), [2, 1, 0]);
        // a package of it
        zip(&z, &[("vise.mod.json", br#"{"schema":"vise.mod.v1","id":"trailer"}"#), ("scripts/main.luau", b"1")]);
        assert_eq!(add(&z, &mods, Some(&bin), &old).unwrap(), "Added: trailer, for VISE.");
        for (_, parts) in &vise(&bin).unwrap().parts {
            part_switch(&parts[0], false).unwrap();
        }
        vise_switch(&bin, false).unwrap();
        assert!(!vise_on(&bin) && vise(&bin).unwrap().whole);
        // its newer version leaves what is off, off
        let mut newer = bundle.to_vec();
        newer[1].1 = b"core2";
        newer[5].1 = b"2";
        zip(&z, &newer);
        add(&z, &mods, Some(&bin), &old).unwrap();
        assert!(!bin.join(PROXY).exists() && !bin.join("plugins/luau.asi").exists());
        assert_eq!(std::fs::read(bin.join("plugins/.disabled/luau.asi")).unwrap(), b"2");
        // the build is made anew
        file(&bin.join("vodka.exe"), b"old");
        keep(&d, "cnf-vodka").unwrap();
        std::fs::remove_dir_all(d.join("layers/cnf-vodka")).unwrap();
        assert!(!restore(&d, "cnf-vodka").unwrap());
        file(&bin.join("vodka.exe"), b"new");
        assert!(restore(&d, "cnf-vodka").unwrap());
        assert!(
            std::fs::read(bin.join("vodka.exe")).unwrap() == b"new"
                && bin.join("packages/.disabled/trailer/vise.mod.json").is_file()
        );
        let v = vise(&bin).unwrap();
        assert!(!v.on && v.whole && v.parts.iter().all(|(_, p)| !p[0].on) && !d.join("data/cnf-vodka/vise-kept").exists());
        // a build that failed left everything there: nothing is put over it
        keep(&d, "cnf-vodka").unwrap();
        file(&bin.join("vise.ini"), b"mine");
        assert!(!restore(&d, "cnf-vodka").unwrap());
        assert_eq!(std::fs::read(bin.join("vise.ini")).unwrap(), b"mine");
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn a_build_finds_the_folder_where_it_looks() {
        for os in [Os::Linux, Os::Windows] {
            let d = temp(&format!("ready-{os:?}"));
            let at = |id: &str, folder: &str| {
                if os == Os::Linux {
                    d.join("layers").join(folder).join("mods")
                } else {
                    d.join("data")
                        .join(id)
                        .join("appdata")
                        .join(if id.starts_with("leila") { "leila" } else { "larp" })
                        .join("mods")
                }
            };
            std::fs::create_dir_all(d.join("layers/cnf-1-3-1/bin")).unwrap();
            // no mods: nothing is made
            ready(os, &d, "cnf-1-3-1-s", "cnf-1-3-1").unwrap();
            assert!(!at("cnf-1-3-1-s", "cnf-1-3-1").exists());
            file(&dir(&d).join("a.dll"), b"x");
            for (id, folder) in [("cnf-1-3-1-s", "cnf-1-3-1"), ("leila-x", "leila")] {
                for _ in 0..2 {
                    ready(os, &d, id, folder).unwrap();
                    assert_eq!(names(&at(id, folder)), [("a.dll".to_string(), true)]);
                }
            }
            ready(os, &d, "cnf-vodka-s", "cnf-vodka").unwrap();
            assert!(!at("cnf-vodka-s", "cnf-vodka").exists());
            // the build's folder goes: the mods stay
            std::fs::remove_dir_all(at("leila-x", "leila").parent().unwrap()).unwrap();
            assert!(dir(&d).join("a.dll").is_file());
            unlink_all(&d);
            assert!(os == Os::Linux || !at("cnf-1-3-1-s", "cnf-1-3-1").exists());
            // a folder of the player's own is not replaced
            let own = d.join("layers/leila");
            for p in [at("leila-x", "leila"), own.join("bin/mods")] {
                file(&p.join("mine.dll"), b"x");
            }
            assert!(ready(os, &d, "leila-x", "leila").unwrap_err().contains("folder of its own"));
            std::fs::remove_dir_all(&d).unwrap();
        }
    }

    #[test]
    fn what_a_start_said_of_the_mods() {
        let s = said(
            "x\nMod ViceHook loaded (Z:\\a\\ViceHook.dll).\n Mod Bad one did not load (Windows error 126): running without it.\nMod Menu: left to ViceHook.dll, which loads the .asi files beside it.\n",
        );
        assert_eq!((s["vicehook"], s["bad one"], s.get("menu")), (Said::Loaded, Said::Failed(126), None));
    }
}
