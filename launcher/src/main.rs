//! PlayVice: one launcher for the title's compatibility layers, on Linux (through Proton) and on Windows. It finds
//! out the system, the graphics card and Proton by itself, asks once for the game folder, and starts the chosen layer
//! the way that layer's own launcher or script does (layers.rs). A layer that is not in the package yet is built from
//! its source first, by the repository's scripts.

#![cfg_attr(windows, windows_subsystem = "windows")]

mod cli;
mod cnf;
mod copies;
mod embed;
mod fit;
mod follow;
mod fx;
mod help;
mod icon;
mod info;
mod installs;
mod jobs;
mod larp;
mod larpini;
mod launch;
mod layers;
mod leila;
mod library;
mod makers;
mod mods;
mod nvheap;
mod offer;
mod pages;
mod panels;
mod perf;
mod run;
mod saves;
mod shaders;
mod single;
mod status;
mod storage;
mod store;
mod system;
mod theme;
mod tools;
#[cfg(target_os = "linux")]
mod touchpad;
mod unzip;
mod update;
mod winter;

use cli::recommend_run;
#[cfg(test)]
use cli::recommend_text;
pub(crate) use jobs::open_folder;
use jobs::{copy_saves, last_line, worker};

use eframe::egui;
use layers::Ctx;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use system::{Os, Vendor};

/// PlayVice's folder: what it builds, downloads and keeps (layers/, data/, scripts/), and how it was found.
struct Place {
    /// The folder in use.
    root: PathBuf,
    /// The first place: where PlayVice's folder is unless the player moved it (store.rs), and where root.txt names
    /// the folder it was moved to.
    base: PathBuf,
    /// PLAY_ROOT named it: it is not moved from the window.
    fixed: bool,
    /// root.txt names a folder that is not there (a drive that is not connected): the first place is used.
    missing: Option<PathBuf>,
}

/// The first place:
/// - PLAY_ROOT names it.
/// - Beside the program when something of it is there already (a package made by build-all, or an earlier start).
/// - Else a folder of the user's own, so that PlayVice.exe by itself can lie anywhere (the desktop, a downloads
///   folder): %LOCALAPPDATA%\PlayVice on Windows, ~/.local/share/PlayVice on Linux.
///
/// A file root.txt there (written by Settings, Game, STORAGE, MOVE) names the folder PlayVice's files were moved to.
fn place() -> Place {
    if let Some(r) = std::env::var_os("PLAY_ROOT").filter(|r| !r.is_empty()) {
        let root = PathBuf::from(r);
        return Place { base: root.clone(), root, fixed: true, missing: None };
    }
    let beside = std::env::current_exe()
        .ok()
        .and_then(|p| p.canonicalize().ok())
        .map(|p| system::plain(&p))
        .and_then(|p| p.parent().map(Path::to_path_buf))
        .unwrap_or_else(|| PathBuf::from("."));
    let base = if ["layers", "data", "source", "source.txt", "scripts", store::POINTER].iter().any(|n| beside.join(n).exists()) {
        beside
    } else {
        match own_place() {
            Some(dir) if std::fs::create_dir_all(&dir).is_ok() => dir,
            _ => beside,
        }
    };
    match store::pointed(&base) {
        Some((dir, true)) => Place { root: dir, base, fixed: false, missing: None },
        Some((dir, false)) => Place { root: base.clone(), base, fixed: false, missing: Some(dir) },
        None => Place { root: base.clone(), base, fixed: false, missing: None },
    }
}

/// The folder PlayVice keeps its files in when nothing is beside its program.
fn own_place() -> Option<PathBuf> {
    let own = if cfg!(windows) {
        std::env::var_os("LOCALAPPDATA").filter(|v| !v.is_empty()).map(PathBuf::from)
    } else {
        std::env::var_os("XDG_DATA_HOME")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
            .or_else(|| Some(system::home().join(".local").join("share")))
    };
    own.map(|o| o.join("PlayVice"))
}

fn root() -> PathBuf {
    place().root
}

/// data/play.cfg: key=value lines (game_dir, last, proton, sandbox, gamescope, cnf_stream_budget, source,
/// THIS PC's fit, cores, core_threads, build_threads, and the LARPCITY box's cnf_weak, cnf_prompts, cnf_heaps and cnf_touchpad; see
/// cnf.rs).
struct Config {
    file: PathBuf,
    values: BTreeMap<String, String>,
}

impl Config {
    fn load(root: &Path) -> Config {
        let file = root.join("data").join("play.cfg");
        let values = std::fs::read_to_string(&file)
            .unwrap_or_default()
            .lines()
            .filter_map(|l| l.split_once('=').map(|(k, v)| (k.trim().to_string(), v.trim().to_string())))
            .collect();
        Config { file, values }
    }
    fn get(&self, k: &str) -> Option<&str> {
        self.values.get(k).map(String::as_str).filter(|v| !v.is_empty())
    }
    fn set(&mut self, k: &str, v: &str) {
        self.values.insert(k.into(), v.into());
        if let Some(d) = self.file.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        let text: String = self.values.iter().map(|(k, v)| format!("{k}={v}\n")).collect();
        let _ = std::fs::write(&self.file, text);
    }
}

/// The folder with the title's executable: the one given, or one folder below it.
fn game_folder(p: &Path) -> Option<PathBuf> {
    if p.join(layers::GAME_EXE).is_file() {
        return Some(p.to_path_buf());
    }
    std::fs::read_dir(p).ok()?.flatten().map(|e| e.path()).find(|d| d.join(layers::GAME_EXE).is_file())
}

#[derive(Default)]
struct Shared {
    status: String,
    busy: bool,
    stop: bool,
    log: Option<PathBuf>,
    /// The log's last line is shown under the status (while a fork is being built).
    tail: bool,
    /// PlayVice's files were moved (store.rs): the program starts again, in the new place.
    relaunch: bool,
    /// The version an update put in this program's place: it runs from the next start.
    updated: Option<String>,
    /// What the start's look at the update address came to (Settings, About shows it).
    update_note: Option<String>,
    /// What the start's look at larp's releases came to (Settings, About shows it), and whether it found one the
    /// window does not show yet.
    release_note: Option<String>,
    release_found: bool,
    /// The same for the forks whose card follows their releases (Leila, Vodka): the fork's key and what was said.
    fork_notes: Vec<(&'static str, String)>,
    /// What the start's search found on this PC (installs.rs), until the window has taken it: the installs, and
    /// the folders of other PlayVices.
    found: Option<(Vec<installs::Install>, Vec<PathBuf>)>,
    /// The game itself is running, since when (not a build or a copy before it).
    playing: Option<std::time::Instant>,
    /// The window closed because a game is on: the program stays, and starts the window again when the game ends.
    closed: bool,
    /// Another start of PlayVice asked for this window (single.rs).
    show: bool,
    /// The build tools were installed (tools.rs): look again, and with `true` go on with the Play that asked.
    tools_done: Option<bool>,
    /// What the last look at the copies of the saves came to (copies.rs): the Saves tab shows it.
    copies_note: Option<Result<(), String>>,
    /// NVIDIA's shader heap was set for this program (nvheap.rs), in MB.
    heap_done: Option<(String, u32)>,
}

/// What outlives the window while it is closed for a game: the worker's state, and this program's path.
static AWAY: std::sync::OnceLock<(Arc<Mutex<Shared>>, Option<PathBuf>)> = std::sync::OnceLock::new();

/// What Play asks when another build on this PC holds a save that is further than the chosen build's.
#[derive(Clone)]
pub(crate) struct SaveOffer {
    /// The line of the choices file: "save cnf-rc 1235" (the build's folder, the other save's count).
    key: String,
    /// The build that has the save, and its title folder.
    pub(crate) from: String,
    title: PathBuf,
    /// The chosen build's name.
    pub(crate) to: String,
    pub(crate) theirs: saves::Mark,
    pub(crate) mine: saves::Mark,
}

/// The furthest save on this PC: where it is, how far, what it calls itself and when it was written.
#[derive(Clone)]
pub(crate) struct OneSave {
    pub(crate) from: String,
    pub(crate) title: PathBuf,
    pub(crate) mark: saves::Mark,
    pub(crate) told: Option<String>,
    pub(crate) at: Option<std::time::SystemTime>,
}

/// The saves on this PC as the Saves tab shows them: read again every two seconds, and after an import.
#[derive(Default)]
pub(crate) struct SavesSeen {
    pub(crate) at: Option<std::time::Instant>,
    /// The folder of the build they were read for.
    pub(crate) key: String,
    pub(crate) mine: Option<saves::Mark>,
    /// The one save of this PC (follow.rs, `furthest`).
    pub(crate) best: Option<OneSave>,
    /// The other saves on this PC: a name, the title folder, how far the save is, and whether it is ahead of this
    /// build's (follow.rs). Other builds' all, and of the ones that were kept or copied those that are ahead.
    pub(crate) others: Vec<(String, PathBuf, Option<saves::Mark>, bool)>,
}

/// What Settings, Mods shows, looked at once in a while: the mods folder, the chosen build's VISE and what its last
/// start said of the mods.
#[derive(Default)]
pub(crate) struct ModsSeen {
    pub(crate) at: Option<std::time::Instant>,
    pub(crate) key: String,
    pub(crate) list: Vec<mods::Mod>,
    pub(crate) scripts: Vec<String>,
    pub(crate) vise: Option<mods::Vise>,
    pub(crate) said: std::collections::HashMap<String, mods::Said>,
}

/// The answers to it.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum SaveAnswer {
    Use,
    Keep,
    Always,
}

/// larp's releases that get a card on this PC: those data/larp-releases.txt knows that came after the cards
/// PlayVice has, the newest and every one that is built.
fn releases_shown(root: &Path, os: Os, card: Vendor) -> Vec<larp::Release> {
    let known = larp::load(root, larp::Flavor::of(os, card));
    larp::shown(&known, larp::base(os, root), &|folder| root.join("layers").join(folder).is_dir())
}

/// What Settings, Game, STORAGE shows of the drives (see `App::space`).
#[derive(Clone, Default)]
struct Space {
    at: Option<std::time::Instant>,
    /// The bytes of PlayVice's own files.
    files: Option<u64>,
    /// The free space, in GiB, of the drive PlayVice's folder is on, and of the one the downloads go to.
    root_free: Option<u64>,
    work_free: Option<u64>,
    /// The bytes of what earlier builds left in the usual place (see `App::old_work`).
    old: Option<u64>,
    /// The compiled shaders of each card that has some, the most first.
    shaders: Vec<shaders::Kept>,
}

/// The chosen card's last session: whose it is, when it was last looked for, and what was found.
#[derive(Default)]
struct Seen {
    key: String,
    at: Option<std::time::Instant>,
    value: Option<perf::Session>,
}

struct App {
    root: PathBuf,
    cfg: Config,
    os: Os,
    gpu: system::Gpu,
    /// The processor and the memory (KiB) found, and how much of them a start takes (the THIS PC box).
    cpu: system::Cpu,
    ram_kib: Option<u64>,
    fit: fit::Fit,
    /// A slider of the box was moved: written to data/play.cfg when the mouse lets go.
    fit_unsaved: bool,
    /// The LARPCITY box: the weak-card preset (every LarpCity card).
    weak: bool,
    /// makers= in data/play.cfg: a new build starts with its makers' settings, not with PlayVice's choices.
    pub(crate) makers: bool,
    /// mods_off= in data/play.cfg: the data folders of the builds that start without mods; and what the Mods
    /// section last saw.
    pub(crate) mods_off: std::collections::BTreeSet<String>,
    pub(crate) mods_seen: ModsSeen,
    /// The LARPCITY box on Linux: larp's opt-in switch (cnf_heaps= of data/play.cfg).
    heaps: bool,
    /// The LARPCITY box on Linux: a touchpad click switches first person (cnf_touchpad= of data/play.cfg, on
    /// unless 0).
    touchpad: bool,
    /// The LARPCITY box's button icons (cnf_prompts= of data/play.cfg).
    prompts: cnf::Prompts,
    /// The controller Linux lists, read again once a second while the window shows the box.
    pad: (Option<cnf::Pad>, std::time::Instant),
    proton: Option<system::Proton>,
    have_bwrap: bool,
    have_gamescope: bool,
    vc_runtime: bool,
    sandbox: bool,
    gamescope: bool,
    game_text: String,
    choice: String,
    /// Everything shown: the layers PlayVice always has, then the forks of forks.txt and the user's own.
    layers: Vec<layers::Layer>,
    forks: Vec<layers::Fork>,
    /// The PlayVice repository on this PC (source= in data/play.cfg): its scripts build what is not in the package.
    source: Option<PathBuf>,
    fork_text: String,
    /// The first place of PlayVice's folder (see `place`), and whether PLAY_ROOT fixed it.
    base: PathBuf,
    root_fixed: bool,
    /// What Settings shows of the drives: when it was asked, the size of PlayVice's files, and the free space
    /// where they are and where the downloads go.
    space: Arc<Mutex<Space>>,
    /// work= in data/play.cfg: the folder the player chose for downloads and builds. None: the scripts' own.
    work: Option<PathBuf>,
    /// larp's releases after the ones PlayVice has cards for (larp.rs), each shown as cards of its own.
    releases: Vec<larp::Release>,
    /// Leila's newest release after the one PlayVice builds by itself (leila.rs): Leila's cards are kept at it.
    leila: Option<larp::Release>,
    vodka: Option<larp::Release>,
    /// The installs the player already had (installs.rs), each shown as cards of its own.
    installs: Vec<installs::Install>,
    shared: Arc<Mutex<Shared>>,
    /// Which forks are in layers/ now, looked up twice a second instead of with every frame.
    have: BTreeMap<&'static str, bool>,
    have_at: Option<std::time::Instant>,
    /// Whether the box for a fork of one's own is open (the Library).
    adding: bool,
    /// The page shown, the settings page's section, and whether the Play page's quick settings are open.
    page: theme::Nav,
    tab: usize,
    quick_open: bool,
    /// The chosen card's own settings file (larp's settings.ini), which data folder it was read for, and when it
    /// was last looked at.
    ini: Option<larpini::File>,
    ini_for: String,
    ini_at: Option<std::time::Instant>,
    /// The card whose Uninstall asks "sure?" now.
    confirm: Option<String>,
    /// The new stable release Play asks about now (offer.rs), when the question came up, and the releases that
    /// got "not now" since this start.
    offer: Option<offer::Offer>,
    offer_at: f64,
    offer_later: Vec<String>,
    /// The installs the start's search found on this PC: their saves and pipelines are there for PlayVice's builds.
    found: Vec<installs::Install>,
    /// The folders of other PlayVices that search found (an older one, a second copy): their builds' saves and
    /// pipelines are there for this one's too.
    others: Vec<PathBuf>,
    /// close_playing= in data/play.cfg: the window closes while a game runs and comes back when it ends.
    pub(crate) away: bool,
    /// save_follow= in data/play.cfg: what Play does about a save that is further on another build.
    pub(crate) follow: follow::Mode,
    /// The question about such a save, while it is asked, and when it came.
    pub(crate) save_offer: Option<SaveOffer>,
    pub(crate) save_at: f64,
    /// PlayVice's picture, for the rail.
    brand: Option<egui::TextureHandle>,
    /// This program's file, as it was when it started (an update renames it), and where updates come from.
    exe: Option<PathBuf>,
    update_from: Option<String>,
    /// PLAY_SHOT=<file.ppm>: a picture of the window after a few frames, then quit (to look at the design).
    /// With it, PLAY_SHOT_PAGE=library|settings shows that page, PLAY_SHOT_TAB=<n> that section of the settings,
    /// PLAY_SHOT_QUICK opens the quick settings, PLAY_SHOT_ADD the box for a fork of one's own, PLAY_SHOT_BUSY shows a
    /// start going on, PLAY_SHOT_SIZE=<w>x<h> sets the window's size and PLAY_SHOT_SCROLL the place in the page.
    /// PLAY_SHOT_T=<seconds> is the time the picture is taken at (2.5 unless given; 0.2 shows a page coming
    /// in), PLAY_SHOT_POINTER=<x>,<y> where the pointer is, PLAY_SHOT_CHECK opens the check of this PC.
    shot: Option<PathBuf>,
    shot_t: Option<f64>,
    shot_pointer: Option<egui::Pos2>,
    frames: u32,
    /// Whether the window moves (motion= of data/play.cfg, on unless 0), its clock (which stands still while the
    /// window is not the one in use), and when the page or the settings section shown now came up: its parts
    /// come in one after the other from then.
    motion: bool,
    /// LOOK: the set of colours (colours= of data/play.cfg; its place in theme::PALETTES) and the size everything
    /// is drawn at (size= in percent, 100 unless set).
    pub(crate) colours: usize,
    pub(crate) zoom: u32,
    clock: f64,
    shown_at: f64,
    /// The layer's own frame counter in the game: "" (off), "mini" or "medium" (fps_counter= of data/play.cfg).
    panel: String,
    /// The newest line of the log of the start that is going on, looked at once a second.
    live: Option<perf::Window>,
    live_at: Option<std::time::Instant>,
    /// The chosen card's last session, summed up beside the window's work.
    session: Arc<Mutex<Seen>>,
    /// What the Saves tab last read of the saves on this PC.
    pub(crate) saves_seen: SavesSeen,
    /// The Saves tab shows the older saves and backups too (closed at every start).
    pub(crate) saves_all: bool,
    /// What was measured (data/measure.txt), the newest first.
    pub(crate) measured: Arc<Mutex<Vec<perf::Measured>>>,
    /// What the build of a card answered when asked what it recommends for this PC: the card and the answer.
    pub(crate) recommended: Arc<Mutex<Option<(String, String)>>>,
    /// Whether the check of this PC is open, and since when.
    checking: bool,
    check_at: f64,
    /// The free space (GiB) where PlayVice is, looked up at the start and with every check.
    free_gib: Option<u64>,
    /// Windows: the build tools and which of them are here, looked at beside the window (tools.rs).
    pub(crate) tools: Arc<Mutex<Option<Vec<(&'static tools::Tool, bool)>>>>,
    /// The question of a Play that needs tools which are not here, and when it came.
    pub(crate) tools_offer: Option<Vec<&'static tools::Tool>>,
    tools_at: f64,
    /// Where the copies of the saves go (copies.rs). None: none are made.
    pub(crate) copies: Option<PathBuf>,
}

impl App {
    fn new() -> App {
        let Place { root, base, fixed: root_fixed, missing } = place();
        let measured = Arc::new(Mutex::new(perf::measured(&root)));
        let cfg = Config::load(&root);
        let os = system::os();
        let gpu = system::gpu();
        let (cpu, ram_kib) = (system::cpu(), system::mem_total_kib());
        let fit = fit::Fit::load(|k| cfg.get(k), &cpu, ram_kib);
        let (weak, heaps) = (cfg.get("cnf_weak") == Some("1"), cfg.get("cnf_heaps") == Some("1"));
        let touchpad = cfg.get("cnf_touchpad") != Some("0");
        let makers = cfg.get("makers") == Some("1");
        let cfg_mods_off = cfg.get("mods_off").unwrap_or_default().split_whitespace().map(str::to_string).collect();
        let prompts = cnf::Prompts::load(cfg.get("cnf_prompts"));
        let proton = if os == Os::Linux { system::find_proton(cfg.get("proton").map(Path::new)) } else { None };
        let have_bwrap = os == Os::Linux && system::which("bwrap").is_some();
        let have_gamescope = os == Os::Linux && system::which("gamescope").is_some();
        let game = cfg.get("game_dir").unwrap_or_default().to_string();
        // PLAY_SHOT_CARD=<id>, with PLAY_SHOT: the card a design picture shows
        let shot_card = std::env::var_os("PLAY_SHOT").and_then(|_| std::env::var("PLAY_SHOT_CARD").ok());
        let last = cfg.get("last").map(str::to_string);
        // the repository: source= in data/play.cfg, else the folder (or link) "source" in the package (build-all.sh
        // makes it), else the folder source.txt in the package names (build-all.ps1 writes it: Windows)
        let named =
            std::fs::read_to_string(root.join("source.txt")).ok().map(|t| PathBuf::from(t.trim())).filter(|p| p.is_absolute());
        let repository = |s: &PathBuf| s.join("launcher").join("build-fork.sh").is_file();
        // A repository of an earlier PlayVice than this program (a package whose PlayVice.exe was updated, or swapped by
        // hand) is passed over: its build scripts do not know this program's cards ("no part named ..."). The one
        // source= names is the player's word and stays.
        let found = [Some(root.join("source")), named].into_iter().flatten().find(repository).filter(|s| !embed::older(s));
        let source = cfg.get("source").map(PathBuf::from).filter(repository).or(found);
        // no repository on this PC: the scripts the program carries, written to scripts/ in PlayVice's folder
        let source = source.or_else(|| embed::unpack(&root));
        let follow = follow::Mode::load(cfg.get("save_follow"));
        let away = cfg.get("close_playing") != Some("0");
        let (mut layers, forks) = layers::all(&root, source.as_deref());
        let shot = std::env::var_os("PLAY_SHOT").map(PathBuf::from);
        // the installs this player already had (Windows; a design picture shows them anywhere)
        let installs = installs::all(&root, os, shot.is_some());
        layers.extend(installs::cards(&installs));
        // larp's releases that came after this PlayVice: what earlier starts found
        let releases = releases_shown(&root, os, gpu.vendor);
        layers.extend(larp::cards(&releases, os, gpu.vendor));
        // Leila's cards: the version they are at and where their files are on this PC
        let (leila, vodka) = (leila::LEILA.newest(&root), leila::VODKA.newest(&root));
        leila::dress(&mut layers, &root, &installs, leila.as_ref());
        leila::dress_vodka(&mut layers, &root, vodka.as_ref());
        // no game folder yet: the one such an install was last started with
        // nothing chosen yet (a first start): an install that is already here, before a card that has to be built
        let first_own = installs.first().map(|a| a.ids().remove(0)).filter(|_| os == Os::Windows);
        let choice = shot_card.or(last).or(first_own).unwrap_or_else(|| "cnf-130-s".to_string());
        let game = if game.trim().is_empty() {
            installs::game_dir_hint(&installs).map(|d| d.display().to_string()).unwrap_or(game)
        } else {
            game
        };
        let cfg_update = cfg.get("update").map(str::to_string);
        let motion = cfg.get("motion") != Some("0");
        let colours = theme::set_palette(cfg.get("colours").unwrap_or(""));
        let zoom = cfg.get("size").and_then(|v| v.parse::<u32>().ok()).filter(|z| pages::SIZES.contains(z)).unwrap_or(100);
        let free_gib = system::free_gib(&root);
        let panel = match cfg.get("fps_counter") {
            Some("mini") => "mini",
            Some("medium") => "medium",
            _ => "",
        }
        .to_string();
        App {
            layers,
            forks,
            source,
            fork_text: String::new(),
            releases,
            leila,
            vodka,
            base,
            root_fixed,
            space: Arc::new(Mutex::new(Space::default())),
            work: cfg.get("work").map(PathBuf::from).filter(|p| p.is_absolute()),
            installs,
            sandbox: have_bwrap && cfg.get("sandbox") != Some("0"),
            gamescope: have_gamescope && cfg.get("gamescope") != Some("0"),
            root,
            cfg,
            os,
            gpu,
            cpu,
            ram_kib,
            fit,
            fit_unsaved: false,
            weak,
            makers,
            mods_off: cfg_mods_off,
            mods_seen: ModsSeen::default(),
            heaps,
            touchpad,
            prompts,
            pad: (cnf::pad(), std::time::Instant::now()),
            proton,
            have_bwrap,
            have_gamescope,
            vc_runtime: os != Os::Windows || system::vc_runtime_present(),
            game_text: game,
            choice,
            shared: Arc::new(Mutex::new(if shot.is_some() && std::env::var_os("PLAY_SHOT_BUSY").is_some() {
                Shared { status: "Starting (a picture of the design, nothing runs)...".into(), busy: true, ..Default::default() }
            } else if let Some(gone) = missing {
                Shared {
                    status: format!(
                        "PlayVice's files were moved to {}, which is not there now (a drive that is not connected?). This start uses the first place.",
                        gone.display()
                    ),
                    ..Default::default()
                }
            } else {
                // PLAY_SAID: what the PlayVice before this one had to say (the window is back after a game)
                Shared {
                    status: std::env::var("PLAY_SAID").ok().filter(|s| !s.trim().is_empty()).unwrap_or_else(|| "Ready.".into()),
                    ..Default::default()
                }
            })),
            have: BTreeMap::new(),
            have_at: None,
            adding: shot.is_some() && std::env::var_os("PLAY_SHOT_ADD").is_some(),
            page: match shot.as_ref().and_then(|_| std::env::var("PLAY_SHOT_PAGE").ok()).as_deref() {
                Some("library") => theme::Nav::Library,
                Some("settings") => theme::Nav::Settings,
                _ => theme::Nav::Play,
            },
            tab: shot.as_ref().and_then(|_| std::env::var("PLAY_SHOT_TAB").ok()).and_then(|v| v.parse().ok()).unwrap_or(0),
            quick_open: shot.is_some() && std::env::var_os("PLAY_SHOT_QUICK").is_some(),
            ini: None,
            ini_for: String::new(),
            ini_at: None,
            confirm: None,
            // PLAY_SHOT_OFFER=leila|larp, with PLAY_SHOT: the question about a new release, for a design picture
            offer: shot.as_ref().and_then(|_| std::env::var("PLAY_SHOT_OFFER").ok()).map(|w| {
                let leila = w == "leila";
                offer::Offer {
                    key: "shot".into(),
                    name: if leila { "Leila 2.2.0".into() } else { "LarpCity 1.4.0".into() },
                    from: if leila { "Leila 2.1.0, Series S".into() } else { "LarpCity 1.3.0, Series S".into() },
                    fork: leila.then_some("Leila"),
                    card: String::new(),
                }
            }),
            offer_at: 0.0,
            offer_later: Vec::new(),
            found: Vec::new(),
            others: Vec::new(),
            away,
            follow,
            // PLAY_SHOT_SAVE, with PLAY_SHOT: the question about a newer save, for a design picture
            save_offer: shot.as_ref().and_then(|_| std::env::var_os("PLAY_SHOT_SAVE")).map(|_| SaveOffer {
                key: "shot".into(),
                from: "LarpCity 1.3.1 RC4".into(),
                title: PathBuf::new(),
                to: "Leila 2.1.0".into(),
                theirs: saves::Mark { count: 1235, slots: 2, bytes: 463_968 },
                mine: saves::Mark { count: 845, slots: 2, bytes: 440_496 },
            }),
            save_at: 0.0,
            brand: None,
            exe: std::env::current_exe().ok().and_then(|p| p.canonicalize().ok()).map(|p| system::plain(&p)),
            update_from: update::source(cfg_update.as_deref()),
            shot_t: shot.as_ref().map(|_| std::env::var("PLAY_SHOT_T").ok().and_then(|v| v.parse().ok()).unwrap_or(2.5)),
            shot_pointer: shot.as_ref().and_then(|_| std::env::var("PLAY_SHOT_POINTER").ok()).and_then(|v| {
                v.split_once(',').and_then(|(x, y)| Some(egui::pos2(x.trim().parse().ok()?, y.trim().parse().ok()?)))
            }),
            checking: shot.is_some() && std::env::var_os("PLAY_SHOT_CHECK").is_some(),
            shot,
            frames: 0,
            motion,
            colours,
            zoom,
            clock: 0.0,
            shown_at: 0.0,
            panel,
            live: None,
            live_at: None,
            session: Arc::new(Mutex::new(Seen::default())),
            saves_seen: SavesSeen::default(),
            saves_all: std::env::var_os("PLAY_SHOT_ALL").is_some(),
            measured,
            recommended: Arc::new(Mutex::new(None)),
            check_at: 0.0,
            free_gib,
            tools: Arc::new(Mutex::new(None)),
            tools_offer: std::env::var_os("PLAY_SHOT")
                .and_then(|_| std::env::var_os("PLAY_SHOT_TOOLS"))
                .map(|_| tools::needed(false)),
            tools_at: 0.0,
            // a design picture touches nobody's saves, unless it is told where
            copies: copies::place()
                .filter(|_| std::env::var_os("PLAY_SHOT").is_none() || std::env::var_os("PLAY_SAVE_COPIES").is_some()),
        }
    }

    /// Whether the window shows what only Windows has. PLAY_SHOT_WINDOWS, with PLAY_SHOT: in a design picture too.
    pub(crate) fn windows_parts(&self) -> bool {
        self.os == Os::Windows || (self.shot.is_some() && std::env::var_os("PLAY_SHOT_WINDOWS").is_some())
    }

    /// The window's start, beside its work: the saves of every card that changed since their last copy are copied to
    /// a place outside PlayVice's folder. Not while a game is on: it may be writing them.
    fn start_copies(&self) {
        let Some(place) = self.copies.clone() else { return };
        let (root, shared) = (self.root.clone(), self.shared.clone());
        std::thread::spawn(move || {
            if run::other_game_running().is_none() {
                copy_saves(&root, &place, &shared);
            }
        });
    }

    /// Looks which build tools are here, beside the window (Windows; asking Visual Studio takes a moment).
    pub(crate) fn look_tools(&self) {
        let (seen, shot) = (self.tools.clone(), self.shot.is_some());
        let look = move || {
            tools::missing(true);
            // a design picture shows one that is missing
            let found =
                tools::needed(true).into_iter().map(|t| (t, t.there() && !(shot && t.name.starts_with("Visual")))).collect();
            *seen.lock().unwrap() = Some(found);
        };
        if shot { look() } else { drop(std::thread::spawn(look)) }
    }

    /// Installs build tools beside the window's work; `play`: the Play that asked goes on when they are here.
    pub(crate) fn install_tools(&mut self, list: Vec<&'static tools::Tool>, play: bool) {
        self.tools_offer = None;
        let log = run::log_path(&self.root, "tools");
        let made = log.parent().map(std::fs::create_dir_all);
        {
            let mut s = self.shared.lock().unwrap();
            if let Some(Err(e)) = made {
                s.status = format!("Stopped: the log could not be made ({e}).");
                return;
            }
            (s.busy, s.stop, s.tail, s.log) = (true, false, true, Some(log.clone()));
            s.status = "Installing the build tools...".to_string();
        }
        let shared = self.shared.clone();
        std::thread::spawn(move || {
            let done = tools::install(&list, &log, &|text| shared.lock().unwrap().status = text, &|| shared.lock().unwrap().stop);
            let mut s = shared.lock().unwrap();
            (s.busy, s.tail) = (false, false);
            s.status = match &done {
                Ok(()) => "The build tools are installed.".to_string(),
                Err(e) => format!("Stopped: {e}"),
            };
            s.tools_done = Some(play && done.is_ok());
        });
    }

    /// Whether the chosen card is one NVIDIA's shader heap can be set for, and the size PlayVice set for its program.
    pub(crate) fn heap(&self) -> Option<Option<String>> {
        let fits = self.windows_parts() && self.gpu.vendor == Vendor::Nvidia;
        let exe = self.heap_exe().filter(|_| fits)?;
        let name = exe.file_name()?.to_string_lossy().into_owned();
        Some(self.cfg.get(&format!("nv_heap_{name}")).map(str::to_string))
    }

    /// Settings, Game, NVIDIA: sets the shader heap for the chosen card's program. Windows asks for permission.
    pub(crate) fn set_heap(&mut self) {
        let Some(exe) = self.heap_exe() else { return };
        let mb = nvheap::size_for(self.gpu.mem_mib);
        let name = exe.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        {
            let mut s = self.shared.lock().unwrap();
            (s.busy, s.stop, s.tail, s.log) = (true, false, false, None);
            s.status = "Setting NVIDIA's shader heap: click Yes when Windows asks for permission.".to_string();
        }
        let shared = self.shared.clone();
        std::thread::spawn(move || {
            let done = nvheap::set(&exe, mb);
            let mut s = shared.lock().unwrap();
            s.busy = false;
            s.status = match done {
                Ok(()) => {
                    s.heap_done = Some((name, mb));
                    "NVIDIA's shader heap is set. It counts from the next start of the game.".to_string()
                }
                Err(e) => format!("Not set: {e}."),
            };
        });
    }

    /// Settings, Game, SHADERS: deletes one card's compiled shaders, beside the window's work.
    pub(crate) fn clear_shaders(&mut self, folder: &str, label: &str) {
        if let Some(unit) = run::other_game_running() {
            self.shared.lock().unwrap().status = format!("Not cleared: a game is running ({unit}). Close it first.");
            return;
        }
        let places = shaders::places(&self.root, folder, &self.ids_in(folder));
        {
            let mut s = self.shared.lock().unwrap();
            (s.busy, s.stop, s.tail, s.log) = (true, false, false, None);
            s.status = format!("Clearing the shaders of {label}...");
        }
        let (shared, space, label) = (self.shared.clone(), self.space.clone(), label.to_string());
        std::thread::spawn(move || {
            let bytes = shaders::size(&places);
            let done = shaders::clear(&places);
            *space.lock().unwrap() = Space::default();
            let mut s = shared.lock().unwrap();
            s.busy = false;
            s.status = match done {
                Ok(()) => format!(
                    "The shaders of {label} are cleared: {:.1} GB. Its next start makes them again (10 to 30 minutes).",
                    bytes as f64 / (1u64 << 30) as f64
                ),
                Err(e) => format!("Not all shaders of {label} could be deleted: {e}"),
            };
        });
    }

    /// Settings, This PC, MEASURE: the chosen card on the same scene every time (see measure_run), as a start of this
    /// program beside the window. STOP ends it.
    pub(crate) fn measure(&mut self) {
        let Some(exe) = self.exe.clone() else { return };
        let (id, label) = (
            self.choice.clone(),
            self.layers.iter().find(|l| l.id == self.choice).map(|l| l.label.to_string()).unwrap_or_default(),
        );
        {
            let mut s = self.shared.lock().unwrap();
            s.busy = true;
            s.stop = false;
            s.tail = false;
            s.log = None;
            s.status = format!(
                "Measuring {label}: the game starts without a window, loads your save, stands still and stops. About four minutes."
            );
        }
        let (shared, root, measured) = (self.shared.clone(), self.root.clone(), self.measured.clone());
        std::thread::spawn(move || {
            let child = std::process::Command::new(&exe)
                .args(["--measure", &id, "200"])
                .env("PLAY_ROOT", &root)
                .env_remove("PLAY_SAID")
                .stdin(std::process::Stdio::null())
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .spawn();
            let done = child.map_err(|e| e.to_string()).and_then(|mut child| {
                loop {
                    if let Some(status) = child.try_wait().map_err(|e| e.to_string())? {
                        break Ok(status.success());
                    }
                    if std::mem::take(&mut shared.lock().unwrap().stop) {
                        // the game is in its own unit, like a game that is played
                        let _ = std::process::Command::new("systemctl")
                            .args(["--user", "stop", &format!("play-{id}-*.scope"), "play-*.scope"])
                            .status();
                    }
                    std::thread::sleep(Duration::from_millis(500));
                }
            });
            let all = perf::measured(&root);
            let mut s = shared.lock().unwrap();
            s.busy = false;
            s.status = match (done, all.first()) {
                (Ok(true), Some(m)) => format!("Measured. {}.", m.text()),
                (Ok(_), _) => "Not measured: the game did not get into its world in time. It needs a save that its first menu offers (play once), and a build that has made its pipelines.".to_string(),
                (Err(e), _) => format!("Not measured: {e}"),
            };
            *measured.lock().unwrap() = all;
        });
    }

    /// Settings, Graphics, FOR THIS PC: asks the chosen build what it recommends for this PC (see recommend_run),
    /// beside the window; `apply` has it write those lines into the build's settings.
    pub(crate) fn recommend(&mut self, apply: bool) {
        let Some(game_dir) = game_folder(Path::new(self.game_text.trim())) else {
            self.shared.lock().unwrap().status = "Set the game folder first (Settings, Game).".to_string();
            return;
        };
        let (ctx, id) = (self.ctx(game_dir), self.choice.clone());
        {
            let mut s = self.shared.lock().unwrap();
            s.busy = true;
            s.stop = false;
            s.tail = false;
            s.log = None;
            s.status = if apply {
                "Writing the recommended settings...".to_string()
            } else {
                "Asking this build what it recommends for this PC (a few seconds)...".to_string()
            };
        }
        let (shared, kept) = (self.shared.clone(), self.recommended.clone());
        std::thread::spawn(move || {
            let done = recommend_run(ctx, &id, apply);
            let mut s = shared.lock().unwrap();
            s.busy = false;
            s.status = match &done {
                Ok(_) if apply => {
                    "The recommended settings are written. They are this build's settings now; change any of them below."
                        .to_string()
                }
                Ok(_) => "Ready.".to_string(),
                Err(e) => format!("No recommendation: {e}."),
            };
            *kept.lock().unwrap() = Some((id, done.unwrap_or_else(|e| e)));
        });
    }

    fn ctx(&self, game_dir: PathBuf) -> Ctx {
        let share = self.share();
        Ctx {
            os: self.os,
            gpu: self.gpu.clone(),
            root: self.root.clone(),
            game_dir,
            proton: self.proton.clone(),
            sandbox: self.sandbox,
            gamescope: self.gamescope,
            cnf_stream_budget: share.stream_budget,
            cnf: cnf::Start {
                weak: self.weak,
                prompts: self.prompts.value(cnf::pad()).to_string(),
                heaps: self.heaps,
                touchpad: self.touchpad,
                panel: self.panel.clone(),
                makers: self.makers,
                mods_off: self.mods_off.clone(),
            },
            source: self.source.clone(),
            cpus: share.cpus,
            game_threads: share.game_threads,
            build_jobs: Some(share.build_jobs),
            installs: self.installs.clone(),
            work: self.work_dir(),
            releases: self.releases.clone(),
            leila: self.leila.clone(),
            vodka: self.vodka.clone(),
            ask: None,
            places: self.places(),
            follow: self.follow,
        }
    }

    /// Every place on this PC where a build keeps saves and pipelines: PlayVice's own builds' folders in data/, those
    /// of the other PlayVices the start's search found, the installs in the Library, the ones the search found,
    /// and what Leila's own launcher keeps. Then the saves that are no build's (`kept`): what an import put in a
    /// save-backups folder, and a copy somebody put in a PlayVice's data folder.
    pub(crate) fn places(&self) -> Vec<follow::Place> {
        let builds = |root: &Path, whose: &str| {
            let mut out: Vec<follow::Place> = std::fs::read_dir(root.join("data"))
                .into_iter()
                .flatten()
                .flatten()
                .filter_map(|e| {
                    let folder = e.file_name().to_string_lossy().into_owned();
                    let ours = folder.starts_with("cnf-") || folder.starts_with("leila");
                    (ours && e.path().join("data").is_dir()).then(|| {
                        follow::Place::build(format!("{}{whose}", self.data_label(&folder)), e.path(), follow::Line::of(&folder))
                    })
                })
                .collect();
            out.sort_by(|a, b| a.root.cmp(&b.root));
            out
        };
        let mut out = builds(&self.root, "");
        for other in &self.others {
            out.extend(builds(other, &format!(" (the PlayVice in {})", other.display())));
        }
        for a in self.installs.iter().chain(&self.found) {
            let line = if a.kind == installs::Kind::Leila { follow::Line::Leila } else { follow::Line::Larp };
            out.push(follow::Place::build(format!("{} ({})", a.name(), a.root.display()), a.home(), line));
        }
        for (name, title) in saves::elsewhere() {
            if let Some(root) = title.parent().and_then(Path::parent) {
                out.push(follow::Place::build(name, root.to_path_buf(), follow::Line::Leila));
            }
        }
        let mut seen = Vec::new();
        out.retain(|p| {
            !seen.contains(&p.root) && {
                seen.push(p.root.clone());
                true
            }
        });
        for root in std::iter::once(&self.root).chain(&self.others) {
            let data = root.join("data");
            for title in saves::scan(&data, 6) {
                if out.iter().any(|p| p.title == title) {
                    continue;
                }
                // data/<build>/save-backups/<time>: what an import kept of that build
                let parts: Vec<String> = title
                    .strip_prefix(&data)
                    .into_iter()
                    .flat_map(|rel| rel.iter())
                    .map(|c| c.to_string_lossy().into_owned())
                    .collect();
                let name = match parts.as_slice() {
                    [folder, kept, time] if kept == "save-backups" => format!("A backup of {} ({time})", self.data_label(folder)),
                    _ => format!("A copy in {}", title.display()),
                };
                out.push(follow::Place::kept(name, title));
            }
        }
        // the copies outside PlayVice's folder: what is left when that folder is gone
        for (folder, time, title) in self.copies.iter().flat_map(|p| copies::all(p)) {
            out.push(follow::Place::kept(format!("A safe copy of {} ({time})", self.data_label(&folder)), title));
        }
        out
    }

    /// The answer about the save. Use and Always bring it here first (the build's own goes to its save-backups);
    /// Keep leaves the build's own and does not ask about this save again. The game starts in all three, unless
    /// the save could not be brought.
    pub(crate) fn answer_save(&mut self, answer: SaveAnswer) {
        let Some(o) = self.save_offer.take() else {
            return;
        };
        if answer == SaveAnswer::Always {
            self.follow = follow::Mode::Always;
            self.cfg.set("save_follow", self.follow.key());
        }
        if answer == SaveAnswer::Keep {
            offer::choose(&self.root, &o.key, false);
        } else if let Err(e) = saves::import(&o.title, &saves::title_dir(&self.card_data()), &self.save_backups()) {
            self.shared.lock().unwrap().status =
                format!("The save of {} was not brought here, and nothing was started. {e}", o.from);
            return;
        }
        self.play_now();
    }

    /// The answer to the question: `Some(true)` updates, `Some(false)` skips this release for good, `None` is
    /// "not now" (asked again at the next start of PlayVice). The game starts in all three.
    pub(crate) fn answer(&mut self, answer: Option<bool>) {
        let Some(o) = self.offer.take() else {
            return;
        };
        match answer {
            Some(yes) => {
                offer::choose(&self.root, &o.key, yes);
                if yes {
                    self.choice = o.card.clone();
                }
                self.reload_layers();
            }
            None => self.offer_later.push(o.key.clone()),
        }
        self.play_saves();
    }
}

enum Ran {
    Stopped,
    /// The game's program or its window was gone while the rest of its start lingered: ended here.
    Closed,
    Code(Option<i32>),
}

impl App {}

impl App {
    /// The folder with the chosen build's program: an install's own, Leila's engine wherever it is, or the one in
    /// layers/.
    pub(crate) fn card_bin(&self) -> PathBuf {
        let id = &self.choice;
        match installs::of(&self.installs, id) {
            Some(a) => a.root.join("bin"),
            None => leila::bin(&self.root, &self.installs)
                .filter(|_| leila::is(id))
                .unwrap_or_else(|| self.root.join("layers").join(self.shared_name()).join("bin")),
        }
    }

    /// The mods folder of the chosen build: the one for all builds, or an install's own.
    pub(crate) fn mods_dir(&self) -> PathBuf {
        match installs::of(&self.installs, &self.choice) {
            Some(a) => a.root.join("mods"),
            None => mods::dir(&self.root),
        }
    }

    /// Looks at the mods again when the build changed, after a change made here, and every two seconds.
    pub(crate) fn refresh_mods(&mut self) {
        let key = self.shared_name();
        if key == self.mods_seen.key && self.mods_seen.at.is_some_and(|t| t.elapsed() < Duration::from_secs(2)) {
            return;
        }
        let dir = self.mods_dir();
        // what a start says of the mods is at the beginning of its log
        let said = perf::logs(&self.root, &key, &self.card_ids()).first().map(|log| {
            use std::io::Read;
            let mut text = Vec::new();
            let _ = std::fs::File::open(log).and_then(|f| f.take(1 << 20).read_to_end(&mut text));
            mods::said(&String::from_utf8_lossy(&text))
        });
        self.mods_seen = ModsSeen {
            at: Some(std::time::Instant::now()),
            list: mods::list(&dir),
            scripts: mods::scripts(&dir),
            vise: mods::vise(&self.card_bin()),
            said: said.unwrap_or_default(),
            key,
        };
    }

    /// Adds the files the player picked or dropped on the window (mods.rs, `add`).
    pub(crate) fn add_mods(&mut self, files: &[PathBuf]) {
        let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
        let old = self.root.join("data").join("mods-replaced").join(secs.to_string());
        let (dir, bin) = (self.mods_dir(), self.card_bin());
        let told: Vec<String> = files
            .iter()
            .map(|f| match mods::add(f, &dir, Some(&bin), &old) {
                Ok(text) => text,
                Err(e) => format!("{} was not added: {e}.", f.file_name().unwrap_or_default().to_string_lossy()),
            })
            .collect();
        self.mods_seen.at = None;
        self.shared.lock().unwrap().status = told.join(" ");
    }

    /// Settings, Graphics, AS ITS MAKERS SET IT: USE and UNDO (makers.rs).
    pub(crate) fn makers_settings(&mut self, back: bool) {
        let (id, who) = (self.choice.clone(), makers::name(&self.choice));
        let Some(file) = self.ini.as_mut() else { return };
        let count = |n: usize| if n == 1 { "1 setting".to_string() } else { format!("{n} settings") };
        let said = match if back { makers::undo(&id, file) } else { makers::apply(&id, file) } {
            Ok(0) if !back => format!("Nothing to change: the graphics settings are {who}'s already."),
            Ok(n) if back => format!("{} back as before.", count(n)),
            Ok(n) => {
                let weak = if self.weak {
                    " \"Weak graphics card\" (Settings, Game) is on and still wins over some of them."
                } else {
                    ""
                };
                format!("{} changed: the graphics are as {who} starts them now.{weak} UNDO puts yours back.", count(n))
            }
            Err(e) => format!("Not changed. {e}"),
        };
        self.shared.lock().unwrap().status = said;
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        if (ctx.zoom_factor() - self.zoom as f32 / 100.0).abs() > 0.001 {
            ctx.set_zoom_factor(self.zoom as f32 / 100.0);
        }
        let (status, busy, log, tail) = {
            let mut s = self.shared.lock().unwrap();
            // PlayVice's files were moved: this program knows the old place, so it starts again
            let found = std::mem::take(&mut s.release_found);
            if found {
                drop(s);
                self.reload_layers();
                s = self.shared.lock().unwrap();
            }
            if let Some(found) = s.found.take() {
                drop(s);
                self.take_found(found);
                s = self.shared.lock().unwrap();
            }
            if let Some((name, mb)) = s.heap_done.take() {
                drop(s);
                self.cfg.set(&format!("nv_heap_{name}"), &mb.to_string());
                s = self.shared.lock().unwrap();
            }
            if let Some(play) = s.tools_done.take() {
                drop(s);
                self.look_tools();
                if play {
                    self.play_now();
                }
                s = self.shared.lock().unwrap();
            }
            // another start of PlayVice: this window comes to the front instead
            if std::mem::take(&mut s.show) {
                ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
                ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
            }
            // a game is on: the window closes. The program stays and starts the window again when the game ends
            // (see main). A few seconds in, so that a start that fails at once is still told here.
            if self.away && self.shot.is_none() && !s.closed && s.playing.is_some_and(|t| t.elapsed() > Duration::from_secs(4)) {
                s.closed = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
            if s.busy {
                ctx.request_repaint_after(Duration::from_millis(500));
            }
            if std::mem::take(&mut s.relaunch) && self.shot.is_none() {
                drop(s);
                self.restart();
                let mut s = self.shared.lock().unwrap();
                s.status = format!("{} Close PlayVice and start it again.", s.status);
                s.busy = true;
                (s.status.clone(), true, None, false)
            } else {
                (s.status.clone(), s.busy, s.log.clone(), s.tail)
            }
        };
        // the window's clock and pointer, for all that is drawn; the clock stands still while another window is in use
        let moving = self.motion && (self.shot.is_some() || ctx.input(|i| i.focused));
        match self.shot_t {
            Some(t) => self.clock = t,
            None if moving => self.clock = ctx.input(|i| i.time),
            None => {}
        }
        let frame = fx::Frame { t: self.clock, pointer: self.shot_pointer.or_else(|| ctx.pointer_latest_pos()), moving };
        fx::set(&ctx, frame);
        let ground = ctx.layer_painter(egui::LayerId::background());
        ground.rect_filled(ctx.content_rect(), 0.0, theme::base());
        winter::backdrop(&ground, ctx.content_rect(), frame);
        self.refresh_live(busy);
        // mods dropped on the window, wherever it is
        let dropped: Vec<PathBuf> =
            ctx.input(|i| i.raw.dropped_files.iter().map(|f| f.path().to_path_buf()).filter(|p| p.is_file()).collect());
        if !dropped.is_empty() && !busy && (layers::larp_like(&self.choice) || installs::is(&self.choice)) {
            self.add_mods(&dropped);
            self.go(theme::Nav::Settings, Some(pages::TAB_MODS));
        }
        if self.have_at.is_none_or(|t| t.elapsed() > Duration::from_millis(400)) {
            self.have = self.layers.iter().map(|l| (l.id, self.present(l))).collect();
            self.have_at = Some(std::time::Instant::now());
        }
        let found = game_folder(Path::new(self.game_text.trim())).is_some();
        let can_play = !busy && found && self.layers.iter().any(|l| l.id == self.choice && (self.has(l) || self.can_build(l)));
        let line = egui::Stroke::new(1.0, theme::LINE);

        self.refresh_ini();
        if self.brand.is_none() {
            let image = egui::ColorImage::from_rgba_unmultiplied([96, 96], &icon::pixels(96));
            self.brand = Some(ctx.load_texture("playvice", image, egui::TextureOptions::LINEAR));
        }

        let bar = egui::Frame::NONE.fill(theme::bar()).inner_margin(egui::Margin { left: 22, right: 16, top: 8, bottom: 8 });
        let shown = egui::Panel::bottom("status").frame(bar).resizable(false).show_separator_line(false).show(ui, |ui| {
            self.status_bar(ui, busy, &status, log.as_deref(), tail);
        });
        ui.painter().hline(shown.response.rect.x_range(), shown.response.rect.top(), line);

        let side = egui::Frame::NONE.fill(theme::side()).inner_margin(egui::Margin { left: 10, right: 10, top: 16, bottom: 12 });
        let shown =
            egui::Panel::left("rail").frame(side).exact_size(92.0).resizable(false).show_separator_line(false).show(ui, |ui| {
                self.rail(ui);
            });
        ui.painter().vline(shown.response.rect.right(), shown.response.rect.y_range(), line);

        egui::CentralPanel::default().frame(egui::Frame::NONE).show(ui, |ui| match self.page {
            theme::Nav::Play => self.play_page(ui, busy, found, can_play),
            theme::Nav::Library => self.library_page(ui, busy, found),
            theme::Nav::Settings => self.settings_page(ui, busy, found),
        });
        // the fairy lights hang from the window's top, before what scrolls past
        let top = ctx.content_rect();
        winter::garland(ui.painter(), top.left() - 20.0, top.right() + 20.0, top.top() - 1.0, frame.t);
        if self.checking {
            self.check_dialog(&ctx, found);
        }
        if self.offer.is_some() {
            self.offer_dialog(&ctx);
        }
        if self.save_offer.is_some() {
            self.save_dialog(&ctx);
        }
        if self.tools_offer.is_some() {
            self.tools_dialog(&ctx, self.tools_at);
        }

        // while it moves, some thirty frames a second; else twice a second, for the status
        ctx.request_repaint_after(Duration::from_millis(if moving { 33 } else { 500 }));
        self.frames += 1;
        if let Some(path) = self.shot.clone() {
            // PLAY_SHOT_FRAMES=<n>: the frame the picture is taken at (to time what a frame costs)
            if self.frames == std::env::var("PLAY_SHOT_FRAMES").ok().and_then(|v| v.parse().ok()).unwrap_or(20) {
                ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::ScreenshotCallback::new(move |img| {
                    let mut out = format!("P6 {} {} 255\n", img.size[0], img.size[1]).into_bytes();
                    for c in &img.pixels {
                        out.extend([c.r(), c.g(), c.b()]);
                    }
                    let _ = std::fs::write(&path, out);
                    std::process::exit(0);
                })));
            }
            ctx.request_repaint();
        }
    }
}

fn main() -> eframe::Result {
    if cli::command(&std::env::args().collect::<Vec<_>>()) {
        return Ok(());
    }
    // PLAY_SHOT_SIZE=<w>x<h>, with PLAY_SHOT: the picture's size
    let size = std::env::var_os("PLAY_SHOT")
        .and_then(|_| std::env::var("PLAY_SHOT_SIZE").ok())
        .and_then(|v| v.split_once('x').and_then(|(w, h)| Some([w.parse::<f32>().ok()?, h.parse::<f32>().ok()?])))
        .unwrap_or([1240.0, 800.0]);
    // one PlayVice at a time: a second start asks the first to come to the front, and ends
    let listener = match std::env::var_os("PLAY_SHOT") {
        Some(_) => None,
        None => match single::claim(&root()) {
            single::Claim::Mine(listener) => Some(listener),
            single::Claim::Other { playing } => {
                eprintln!(
                    "PlayVice is running already{}",
                    if playing {
                        ": its window is closed while the game runs, and opens when the game ends."
                    } else {
                        ": its window was asked to the front."
                    }
                );
                return Ok(());
            }
            single::Claim::Unknown => None,
        },
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size(size)
            .with_min_inner_size([940.0, 620.0])
            .with_title("PlayVice")
            .with_app_id("playvice")
            .with_icon(Arc::new(theme::icon(64))),
        ..Default::default()
    };
    let result = eframe::run_native(
        "PlayVice",
        options,
        Box::new(move |cc| {
            let app = App::new();
            // after the settings are read: the colours are the player's
            theme::setup(&cc.egui_ctx);
            app.start_update();
            app.start_release_check();
            app.start_search();
            app.start_copies();
            if app.windows_parts() {
                app.look_tools();
            }
            let _ = AWAY.set((app.shared.clone(), app.exe.clone()));
            if let Some(listener) = listener {
                let (shared, window) = (app.shared.clone(), cc.egui_ctx.clone());
                single::answer(listener, &app.root, move || {
                    let mut s = shared.lock().unwrap();
                    if !s.closed {
                        s.show = true;
                        window.request_repaint();
                    }
                    s.closed
                });
            }
            Ok(Box::new(app))
        }),
    );
    // The window closed because a game is on: the program stays for as long as the game's start runs (it is this
    // program's), then starts PlayVice again, with what there is to say, and ends.
    if let Some((shared, exe)) = AWAY.get()
        && shared.lock().unwrap().closed
    {
        while shared.lock().unwrap().busy {
            std::thread::sleep(Duration::from_millis(300));
        }
        let said = shared.lock().unwrap().status.clone();
        if let Some(exe) = exe {
            single::leave();
            let _ = std::process::Command::new(exe).env("PLAY_SAID", said).spawn();
        }
    }
    #[cfg(windows)]
    if let Err(e) = &result {
        cannot_open(e);
    }
    result
}

/// A Windows program without a console has nowhere to print why no window came.
#[cfg(windows)]
fn cannot_open(why: &eframe::Error) {
    #[link(name = "user32")]
    unsafe extern "system" {
        fn MessageBoxW(owner: *const u8, text: *const u16, title: *const u16, kind: u32) -> i32;
    }
    const ERROR_IN_FRONT: u32 = 0x10 | 0x1_0000;
    let text16 = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let body = text16(&format!(
        "PlayVice could not open its window.\n\nIt draws with DirectX 12, which this PC did not provide. Update Windows, install the latest driver for your graphics card (from NVIDIA, AMD or Intel) and restart.\n\nDetails: {why}"
    ));
    let title = text16("PlayVice could not start");
    // SAFETY: both strings are NUL-terminated and outlive the call; no owner window.
    unsafe { MessageBoxW(std::ptr::null(), body.as_ptr(), title.as_ptr(), ERROR_IN_FRONT) };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_recommendation_is_larp_s_own_words_without_the_rest_of_the_log() {
        let log = "0024:fixme:ntdll:x stub\nthis PC        A card, 8 GB\nclass          Rtx40, Gb8\n0130:fixme:d3d:y stub\n\nRecommended (now -> recommended):\n  texture_detail : default -> 1 level down\n\nNothing was changed. `larp recommend --apply` writes these lines.\n[larp exited with code 0]\n";
        assert_eq!(
            recommend_text(log).as_deref(),
            Some(
                "this PC        A card, 8 GB\nclass          Rtx40, Gb8\n\nRecommended (now -> recommended):\n  texture_detail : default -> 1 level down"
            )
        );
        // a build without the command: its complaint is not an answer
        assert_eq!(recommend_text("error: unrecognized subcommand 'recommend'\n[larp exited with code 2]\n"), None);
    }
}
