//! PlayVice: one launcher for the title's compatibility layers, on Linux (through Proton) and on Windows. It finds
//! out the system, the graphics card and Proton by itself, asks once for the game folder, and starts the chosen layer
//! the way that layer's own launcher or script does (layers.rs). A layer that is not in the package yet is built from
//! its source first, by the repository's scripts.

#![cfg_attr(windows, windows_subsystem = "windows")]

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
mod larp;
mod larpini;
mod layers;
mod leila;
mod makers;
mod mods;
mod nvheap;
mod offer;
mod pages;
mod perf;
mod run;
mod saves;
mod shaders;
mod single;
mod store;
mod system;
mod theme;
mod tools;
#[cfg(target_os = "linux")]
mod touchpad;
mod unzip;
mod update;
mod winter;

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
        std::env::var_os("XDG_DATA_HOME").filter(|v| !v.is_empty()).map(PathBuf::from).or_else(|| Some(system::home().join(".local").join("share")))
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
        let Place {
            root,
            base,
            fixed: root_fixed,
            missing,
        } = place();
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
        let named = std::fs::read_to_string(root.join("source.txt")).ok().map(|t| PathBuf::from(t.trim())).filter(|p| p.is_absolute());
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
        let game = if game.trim().is_empty() { installs::game_dir_hint(&installs).map(|d| d.display().to_string()).unwrap_or(game) } else { game };
        let cfg_update = cfg.get("update").map(str::to_string);
        let motion = cfg.get("motion") != Some("0");
        let colours = theme::set_palette(cfg.get("colours").unwrap_or(""));
        let zoom = cfg
            .get("size")
            .and_then(|v| v.parse::<u32>().ok())
            .filter(|z| pages::SIZES.contains(z))
            .unwrap_or(100);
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
                Shared { status: format!("PlayVice's files were moved to {}, which is not there now (a drive that is not connected?). This start uses the first place.", gone.display()), ..Default::default() }
            } else {
                // PLAY_SAID: what the PlayVice before this one had to say (the window is back after a game)
                Shared { status: std::env::var("PLAY_SAID").ok().filter(|s| !s.trim().is_empty()).unwrap_or_else(|| "Ready.".into()), ..Default::default() }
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
            offer: shot
                .as_ref()
                .and_then(|_| std::env::var("PLAY_SHOT_OFFER").ok())
                .map(|w| {
                    let leila = w == "leila";
                    offer::Offer {
                        key: "shot".into(),
                        name: if leila {
                            "Leila 2.2.0".into()
                        } else {
                            "LarpCity 1.4.0".into()
                        },
                        from: if leila {
                            "Leila 2.1.0, Series S".into()
                        } else {
                            "LarpCity 1.3.0, Series S".into()
                        },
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
            shot_pointer: shot.as_ref().and_then(|_| std::env::var("PLAY_SHOT_POINTER").ok()).and_then(|v| v.split_once(',').and_then(|(x, y)| Some(egui::pos2(x.trim().parse().ok()?, y.trim().parse().ok()?)))),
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
            tools_offer: std::env::var_os("PLAY_SHOT").and_then(|_| std::env::var_os("PLAY_SHOT_TOOLS")).map(|_| tools::needed(false)),
            tools_at: 0.0,
            // a design picture touches nobody's saves, unless it is told where
            copies: copies::place().filter(|_| std::env::var_os("PLAY_SHOT").is_none() || std::env::var_os("PLAY_SAVE_COPIES").is_some()),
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
            let found = tools::needed(true).into_iter().map(|t| (t, t.there() && !(shot && t.name.starts_with("Visual")))).collect();
            *seen.lock().unwrap() = Some(found);
        };
        if shot { look() } else { drop(std::thread::spawn(look)) }
    }

    /// The tools the chosen card's Play needs for a build and that are not on this PC.
    fn play_needs(&self) -> Vec<&'static tools::Tool> {
        let id = self.choice.as_str();
        let Some(layer) = self.layers.iter().find(|l| l.id == id).filter(|_| self.os == Os::Windows && !installs::is(id)) else {
            return Vec::new();
        };
        let update = leila::line(id).zip(if leila::is(id) { self.leila.as_ref() } else { self.vodka.as_ref() }).is_some_and(|(fork, r)| fork.wanted(&self.root, r));
        if self.present(layer) && !update { Vec::new() } else { tools::missing(leila::is(id)) }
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

    /// The program of the chosen card that NVIDIA's shader heap is set for.
    fn heap_exe(&self) -> Option<PathBuf> {
        let l = self.layers.iter().find(|l| l.id == self.choice).filter(|l| layers::larp_like(l.id))?;
        if leila::is(l.id) {
            return leila::bin(&self.root, &self.installs).map(|b| b.join("leila.exe"));
        }
        if l.id.starts_with("cnf-vodka") {
            return Some(self.root.join("layers").join("cnf-vodka").join("bin").join("vodka.exe"));
        }
        Some(self.root.join("layers").join(l.file_on(self.os, self.gpu.vendor)))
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
                Ok(()) => format!("The shaders of {label} are cleared: {:.1} GB. Its next start makes them again (10 to 30 minutes).", bytes as f64 / (1u64 << 30) as f64),
                Err(e) => format!("Not all shaders of {label} could be deleted: {e}"),
            };
        });
    }

    /// The cards that write to a data folder (its consoles).
    fn ids_in(&self, folder: &str) -> Vec<&'static str> {
        self.layers.iter().filter(|l| !installs::is(l.id) && self.folder_of(l.id) == folder).map(|l| l.id).collect()
    }

    /// COPY LOG: what somebody who helps needs, in one text (help.rs).
    fn help_text(&self, status: &str) -> String {
        let card = self.layers.iter().find(|l| l.id == self.choice);
        let mut facts = vec![
            format!("PlayVice {} on {}", update::VERSION, if self.os == Os::Linux { "Linux" } else { "Windows" }),
            self.pc_line(),
            card.map(|l| format!("Chosen: {} ({})", l.label, if self.has(l) { "built" } else { "not built" })).unwrap_or_else(|| "Chosen: no card".into()),
            format!("Status: {status}"),
        ];
        if let Some(p) = &self.proton {
            facts.push(format!("Proton: {}", p.shown()));
        }
        if let Some(gb) = system::free_gib(&self.root) {
            facts.push(format!("Free space: {gb} GB"));
        }
        if let Some(list) = self.tools.lock().unwrap().as_ref() {
            facts.push(list.iter().map(|(t, there)| format!("{}: {}", t.name, if *there { "yes" } else { "no" })).collect::<Vec<_>>().join(", "));
        }
        help::text(&facts, help::newest_log(&self.root).as_deref(), &help::names())
    }

    /// The window's start: what an earlier update left is removed, and the update address is looked at, beside the
    /// window's work. A newer PlayVice is put in this one's place and runs from the next start.
    fn start_update(&self) {
        let (Some(exe), false) = (self.exe.clone(), self.shot.is_some()) else {
            return;
        };
        update::clean(&exe);
        let Some(from) = self.update_from.clone() else {
            return;
        };
        let shared = self.shared.clone();
        let scratch = self.root.join("data").join("update");
        std::thread::spawn(move || match update::run(&from, &exe, &scratch) {
            Ok(Some(version)) => {
                let mut s = shared.lock().unwrap();
                if !s.busy {
                    s.status = format!("PlayVice {version} is installed: it runs from the next start (Settings, About has Restart).");
                }
                s.update_note = Some(format!("PlayVice {version} was fetched at this start."));
                s.updated = Some(version);
            }
            Ok(None) => shared.lock().unwrap().update_note = Some("Looked at this start: this is the newest.".into()),
            Err(e) => shared.lock().unwrap().update_note = Some(format!("The last look failed: {e}.")),
        });
    }

    /// The window's start, beside its work: the usual places of this PC are searched for LarpCity and Leila installs
    /// (installs.rs). The window takes what was found.
    fn start_search(&self) {
        // PLAY_SHOT_SEARCH, with PLAY_SHOT: the search runs for the picture too
        if self.shot.is_some() && std::env::var_os("PLAY_SHOT_SEARCH").is_none() {
            return;
        }
        let (root, os, shared) = (self.root.clone(), self.os, self.shared.clone());
        std::thread::spawn(move || {
            let found = installs::search(os, &root, own_place());
            shared.lock().unwrap().found = Some(found);
        });
    }

    /// What the start's search found: kept for the saves and pipelines in it, and on Windows put in the Library,
    /// once (one the player took out stays out).
    fn take_found(&mut self, (found, others): (Vec<installs::Install>, Vec<PathBuf>)) {
        (self.found, self.others) = (found, others);
        if !self.takes_installs() || self.shot.is_some() {
            return;
        }
        let added = installs::take_in(&self.root, &self.found, &self.installs);
        if !added.is_empty() {
            self.reload_layers();
            let mut s = self.shared.lock().unwrap();
            if !s.busy {
                s.status = format!("Found on this PC and put in your Library: {}.", added.iter().map(|d| d.display().to_string()).collect::<Vec<_>>().join(", "));
            }
        }
    }

    /// The window's start, beside its work: larp's repository is asked for its releases. One that came after the
    /// cards PlayVice has is kept in data/larp-releases.txt and gets a card (the window puts it in the Library).
    fn start_release_check(&self) {
        if self.shot.is_some() {
            return;
        }
        let (root, os, card, shared) = (self.root.clone(), self.os, self.gpu.vendor, self.shared.clone());
        let before: Vec<String> = self.releases.iter().map(|r| r.tag.clone()).collect();
        let forks_before = [
            self.leila.as_ref().map(|r| r.tag.clone()),
            self.vodka.as_ref().map(|r| r.tag.clone()),
        ];
        std::thread::spawn(move || {
            let flavor = larp::Flavor::of(os, card);
            let found = larp::check(flavor, &larp::load(&root, flavor));
            let forks_found: Vec<_> = leila::LINES.iter().map(|fork| fork.check()).collect();
            let mut s = shared.lock().unwrap();
            // Leila, Vodka: a release after the engine that is here is offered at the card's next Play
            for ((fork, found), before) in leila::LINES.iter().zip(forks_found).zip(forks_before) {
                let name = fork.name;
                let said = match found {
                    Err(e) => format!("The last look failed: {e}."),
                    Ok(found) => {
                        fork.remember(&root, &found);
                        match fork.newest(&root) {
                            Some(r) if before.as_deref() != Some(r.tag.as_str()) => {
                                s.release_found = true;
                                if !s.busy {
                                    s.status = format!(
                                        "New from {name}: {}. Play on its card asks whether you want it.",
                                        r.version.text()
                                    );
                                }
                                format!(
                                    "Found at this start: {name} {} ({}). Play on {name}'s card asks whether to update.",
                                    r.version.text(),
                                    r.tag
                                )
                            }
                            Some(r) => format!(
                                "Looked at this start: {name} {} ({}) is the newest.",
                                r.version.text(),
                                r.tag
                            ),
                            None => format!(
                                "Looked at this start: nothing newer than {name} {}.",
                                fork.base.text()
                            ),
                        }
                    }
                };
                s.fork_notes.retain(|(key, _)| *key != fork.key);
                s.fork_notes.push((fork.key, said));
            }
            match found {
                Err(e) => s.release_note = Some(format!("The last look failed: {e}.")),
                Ok(found) => {
                    larp::remember(&root, flavor, &found);
                    let now = releases_shown(&root, os, card);
                    match now.first() {
                        Some(r) if !before.contains(&r.tag) => {
                            s.release_note = Some(format!("Found at this start: LarpCity {} ({}). It has a card in the Library.", r.version.text(), r.tag));
                            s.release_found = true;
                            if !s.busy && !s.status.starts_with("New from ") {
                                s.status = format!(
                                    "New from larp: LarpCity {}. It is in your Library and builds on its first Play.",
                                    r.version.text()
                                );
                            }
                        }
                        Some(r) => s.release_note = Some(format!("Looked at this start: LarpCity {} ({}) is the newest, and it has a card.", r.version.text(), r.tag)),
                        None => s.release_note = Some("Looked at this start: nothing newer than the cards PlayVice has.".into()),
                    }
                }
            }
        });
    }

    /// Starts the program again (after an update) and ends this one.
    fn restart(&self) {
        if let Some(exe) = &self.exe {
            // the new one takes this one's place as the only PlayVice
            single::leave();
            if std::process::Command::new(exe).env_remove("PLAY_SAID").spawn().is_ok() {
                std::process::exit(0);
            }
        }
    }

    fn present(&self, l: &layers::Layer) -> bool {
        // Leila: PlayVice's own build of its engine, or the engine of a Leila that is installed already
        if leila::is(l.id) {
            return leila::bin(&self.root, &self.installs).is_some();
        }
        self.root.join("layers").join(l.file_on(self.os, self.gpu.vendor)).is_file()
    }

    /// The same for the window, from the list kept in `have`.
    fn has(&self, l: &layers::Layer) -> bool {
        self.have.get(l.id).copied().unwrap_or_else(|| self.present(l))
    }

    /// A layer that is not in the package can be built here: with the repository known.
    fn buildable(&self) -> bool {
        self.source.is_some()
    }

    /// This card can be built here. An install of the player's own is never built: it is there or it is not.
    fn can_build(&self, l: &layers::Layer) -> bool {
        self.buildable() && !installs::is(l.id)
    }

    /// Where sources are downloaded to and the game programs built: the folder chosen in Settings, else the build
    /// scripts' own (PLAY_WORK, or play-build in the user's cache folder).
    fn work_dir(&self) -> Option<PathBuf> {
        self.work.clone().or_else(layers::work_named).or_else(|| Some(layers::work_for(&self.root, layers::work_usual(), &system::same_drive)))
    }

    /// What earlier builds left in the scripts' usual place on the system drive, when builds go elsewhere now: not
    /// used any more.
    fn old_work(&self) -> Option<PathBuf> {
        let usual = layers::work_usual()?;
        (Some(&usual) != self.work_dir().as_ref() && std::fs::read_dir(&usual).is_ok_and(|mut d| d.next().is_some())).then_some(usual)
    }

    /// Settings, This PC, MEASURE: the chosen card on the same scene every time (see measure_run), as a start of this
    /// program beside the window. STOP ends it.
    pub(crate) fn measure(&mut self) {
        let Some(exe) = self.exe.clone() else { return };
        let (id, label) = (
            self.choice.clone(),
            self.layers
                .iter()
                .find(|l| l.id == self.choice)
                .map(|l| l.label.to_string())
                .unwrap_or_default(),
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
        let (shared, root, measured) = (
            self.shared.clone(),
            self.root.clone(),
            self.measured.clone(),
        );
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
                            .args([
                                "--user",
                                "stop",
                                &format!("play-{id}-*.scope"),
                                "play-*.scope",
                            ])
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
            s.status = if apply { "Writing the recommended settings...".to_string() } else { "Asking this build what it recommends for this PC (a few seconds)...".to_string() };
        }
        let (shared, kept) = (self.shared.clone(), self.recommended.clone());
        std::thread::spawn(move || {
            let done = recommend_run(ctx, &id, apply);
            let mut s = shared.lock().unwrap();
            s.busy = false;
            s.status = match &done {
                Ok(_) if apply => "The recommended settings are written. They are this build's settings now; change any of them below.".to_string(),
                Ok(_) => "Ready.".to_string(),
                Err(e) => format!("No recommendation: {e}."),
            };
            *kept.lock().unwrap() = Some((id, done.unwrap_or_else(|e| e)));
        });
    }

    /// Settings, Game, STORAGE: deletes that folder (sources, downloads and build output; every build can be made
    /// again). Beside the window's work.
    fn delete_old_work(&mut self) {
        let Some(old) = self.old_work() else { return };
        {
            let mut s = self.shared.lock().unwrap();
            s.busy = true;
            s.stop = false;
            s.tail = false;
            s.log = None;
            s.status = format!("Deleting {}...", old.display());
        }
        let (shared, space) = (self.shared.clone(), self.space.clone());
        std::thread::spawn(move || {
            let done = store::remove_tree(&old);
            *space.lock().unwrap() = Space::default();
            let mut s = shared.lock().unwrap();
            s.busy = false;
            s.status = match done {
                Ok(()) => format!("{} is deleted.", old.display()),
                Err(e) => format!("Not all of {} could be deleted: {e}", old.display()),
            };
        });
    }

    /// Settings, Game, DOWNLOADS: another folder for what is downloaded and built from now on (None: the usual
    /// one again). What the folder before holds stays there: nothing is moved or deleted.
    fn set_work(&mut self, picked: Option<&Path>) {
        let before = self.work_dir();
        let new = picked.map(layers::work_in);
        if let Some(dir) = &new {
            // it has to take files: tried now, not in the middle of a build
            let probe = dir.join("playvice-write-test.tmp");
            let made = std::fs::create_dir_all(dir).and_then(|_| std::fs::write(&probe, b"x"));
            let _ = std::fs::remove_file(&probe);
            if let Err(e) = made {
                self.shared.lock().unwrap().status = format!("Not changed: PlayVice cannot write in {} ({e}).", dir.display());
                return;
            }
        }
        self.cfg.set("work", &new.as_ref().map(|d| d.display().to_string()).unwrap_or_default());
        self.work = new;
        let now = self.work_dir().map(|d| d.display().to_string()).unwrap_or_default();
        let left = before.filter(|b| Some(b) != self.work_dir().as_ref() && std::fs::read_dir(b).is_ok_and(|mut d| d.next().is_some()));
        self.shared.lock().unwrap().status = match left {
            Some(old) => format!("Downloads and builds go to {now} from now on. What was downloaded before stays in {}: the builds you have keep working, and that folder is yours to delete for its space.", old.display()),
            None => format!("Downloads and builds go to {now} from now on."),
        };
    }

    /// The sizes Settings shows, asked beside the window's work and again every ten seconds while they are shown.
    fn space(&self) -> Space {
        let mut seen = self.space.lock().unwrap();
        if seen.at.is_none_or(|t| t.elapsed() > Duration::from_secs(10)) {
            seen.at = Some(std::time::Instant::now());
            let (root, work, shared) = (self.root.clone(), self.work_dir(), self.space.clone());
            // the size of what earlier builds left is a long walk: asked once
            let old = if seen.old.is_none() { self.old_work() } else { None };
            let folders: std::collections::BTreeSet<String> = self.layers.iter().filter(|l| layers::larp_like(l.id) && !installs::is(l.id)).map(|l| self.folder_of(l.id)).collect();
            let cards: Vec<(String, String, Vec<&'static str>)> = folders.into_iter().map(|f| (f.clone(), self.data_label(&f), self.ids_in(&f))).collect();
            let ask = move || {
                if let Some(bytes) = old.map(|o| store::measure(&o).map(|s| s.bytes).unwrap_or(0)) {
                    shared.lock().unwrap().old = Some(bytes);
                }
                let free = |dir: &Path| dir.ancestors().find(|a| a.exists()).and_then(system::free_gib);
                let (files, root_free, work_free) = (store::size(&root).bytes, free(&root), work.as_deref().and_then(free));
                let mut kept: Vec<shaders::Kept> = cards.into_iter().map(|(folder, label, ids)| shaders::Kept { bytes: shaders::size(&shaders::places(&root, &folder, &ids)), folder, label }).filter(|k| k.bytes >= 1 << 20).collect();
                kept.sort_by_key(|k| std::cmp::Reverse(k.bytes));
                let mut seen = shared.lock().unwrap();
                (seen.files, seen.root_free, seen.work_free, seen.shaders) = (Some(files), root_free, work_free, kept);
            };
            if self.shot.is_some() {
                drop(seen);
                ask();
                return self.space.lock().unwrap().clone();
            }
            std::thread::spawn(ask);
        }
        seen.clone()
    }

    /// Settings, Game, STORAGE, MOVE: all of PlayVice's own files go to another folder (None: back to the first
    /// place), and the program starts again there. Beside the window's work; the line at the bottom says how far it is.
    fn move_store(&mut self, picked: Option<&Path>) {
        let say = |text: String| self.shared.lock().unwrap().status = text;
        if self.root_fixed {
            return say("PlayVice's folder is named by PLAY_ROOT here: change that instead.".into());
        }
        if let Some(unit) = run::other_game_running() {
            return say(format!("A game or test run is going ({unit}). Close it first: its files cannot move while it runs."));
        }
        let dest = picked.map(store::dest_in).unwrap_or_else(|| self.base.clone());
        if let Err(e) = store::check(&self.root, &dest, self.os == Os::Linux, &|d| d.ancestors().find(|a| a.exists()).and_then(system::free_gib).map(|g| g << 30)) {
            return say(format!("Not moved. {e}"));
        }
        {
            let mut s = self.shared.lock().unwrap();
            s.busy = true;
            s.stop = false;
            s.tail = false;
            s.log = None;
            s.status = format!("Moving PlayVice's files to {}...", dest.display());
        }
        let (base, root, shared) = (self.base.clone(), self.root.clone(), self.shared.clone());
        std::thread::spawn(move || {
            if cfg!(windows) {
                mods::unlink_all(&root);
            }
            let total = store::size(&root).bytes;
            let done = Arc::new(std::sync::atomic::AtomicU64::new(0));
            let mover = {
                let (base, root, dest, done) = (base.clone(), root.clone(), dest.clone(), done.clone());
                std::thread::spawn(move || store::move_all(&base, &root, &dest, &done))
            };
            let gib = |b: u64| b as f64 / (1u64 << 30) as f64;
            while !mover.is_finished() {
                let copied = done.load(std::sync::atomic::Ordering::Relaxed);
                if copied > 0 {
                    shared.lock().unwrap().status = format!("Moving PlayVice's files to {}: {:.1} of {:.1} GB. Leave PlayVice open until it is done.", dest.display(), gib(copied), gib(total));
                }
                std::thread::sleep(Duration::from_millis(300));
            }
            let result = mover.join().unwrap_or_else(|_| Err("the move stopped on an error of PlayVice's own".into()));
            let mut s = shared.lock().unwrap();
            s.busy = false;
            match result {
                Ok(note) => {
                    s.status = format!("PlayVice's files are in {} now.{}", dest.display(), note.map(|n| format!(" {n}")).unwrap_or_default());
                    s.relaunch = true;
                }
                Err(e) => s.status = format!("Not moved: everything is where it was. {e}"),
            }
        });
    }

    /// Installs a player already has are taken in on Windows (and shown in a design picture).
    fn takes_installs(&self) -> bool {
        self.os == Os::Windows || self.shot.is_some()
    }

    /// The cards again, after a list changed.
    fn reload_layers(&mut self) {
        (self.layers, self.forks) = layers::all(&self.root, self.source.as_deref());
        self.installs = installs::all(&self.root, self.os, self.shot.is_some());
        self.layers.extend(installs::cards(&self.installs));
        self.releases = releases_shown(&self.root, self.os, self.gpu.vendor);
        self.layers
            .extend(larp::cards(&self.releases, self.os, self.gpu.vendor));
        (self.leila, self.vodka) = (
            leila::LEILA.newest(&self.root),
            leila::VODKA.newest(&self.root),
        );
        leila::dress(
            &mut self.layers,
            &self.root,
            &self.installs,
            self.leila.as_ref(),
        );
        leila::dress_vodka(&mut self.layers, &self.root, self.vodka.as_ref());
        self.have_at = None;
    }

    /// ADD A GAME YOU ALREADY HAVE: its folder goes into data/installs.txt and its card is shown and chosen.
    fn add_install(&mut self, picked: &Path) {
        let status = match installs::add(&self.root, picked, &self.installs) {
            Ok(id) => {
                self.reload_layers();
                let name = self.layers.iter().find(|l| l.id == id).map(|l| l.label).unwrap_or_default();
                self.choice = id;
                self.cfg.set("last", &self.choice);
                format!("{name} is in your Library. It is used where it stands: its pipelines, saves and settings stay as they are.")
            }
            Err(e) => format!("Nothing added. {e}"),
        };
        self.shared.lock().unwrap().status = status;
    }

    /// Takes an install out of PlayVice's list. The install itself stays as it is.
    fn forget_install(&mut self, id: &str) {
        let Some(a) = installs::of(&self.installs, id).cloned() else { return };
        let status = match installs::forget(&self.root, &a) {
            Ok(()) => {
                self.reload_layers();
                if !self.layers.iter().any(|l| l.id == self.choice) {
                    self.choice = self.listed().first().map(|l| l.id.to_string()).unwrap_or_default();
                    self.cfg.set("last", &self.choice);
                }
                format!("Taken out of PlayVice's list. The install itself is untouched: {}", a.root.display())
            }
            Err(e) => format!("Not taken out. {e}"),
        };
        self.shared.lock().unwrap().status = status;
    }

    /// What a start is given of this PC: automatic, or as the THIS PC box says.
    fn share(&self) -> fit::Share {
        let budget = self.cfg.get("cnf_stream_budget").and_then(|v| v.trim().parse().ok());
        self.fit.share(&self.cpu, self.ram_kib, budget)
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
            cnf: cnf::Start { weak: self.weak, prompts: self.prompts.value(cnf::pad()).to_string(), heaps: self.heaps, touchpad: self.touchpad, panel: self.panel.clone(), makers: self.makers, mods_off: self.mods_off.clone() },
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
                    (ours && e.path().join("data").is_dir()).then(|| follow::Place::build(format!("{}{whose}", self.data_label(&folder)), e.path(), follow::Line::of(&folder)))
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
        out.retain(|p| !seen.contains(&p.root) && { seen.push(p.root.clone()); true });
        for root in std::iter::once(&self.root).chain(&self.others) {
            let data = root.join("data");
            for title in saves::scan(&data, 6) {
                if out.iter().any(|p| p.title == title) {
                    continue;
                }
                // data/<build>/save-backups/<time>: what an import kept of that build
                let parts: Vec<String> = title.strip_prefix(&data).into_iter().flat_map(|rel| rel.iter()).map(|c| c.to_string_lossy().into_owned()).collect();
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

    /// The ADD A FORK box: the address goes into data/own-forks.txt and the fork is shown and chosen.
    fn add_fork(&mut self) {
        let status = match layers::add_own(&self.root, &self.fork_text, &self.layers, &self.forks) {
            Ok(id) => {
                self.reload_layers();
                self.fork_text.clear();
                let name = self.layers.iter().find(|l| l.id == id).map(|l| l.label).unwrap_or_default();
                self.choice = id;
                format!("{name} is in the list: press Play to build and start it.")
            }
            Err(e) => format!("No fork added. {e}"),
        };
        self.shared.lock().unwrap().status = status;
    }

    /// The new stable release the chosen card's Play asks about first: one that came after what the card runs and
    /// that the player has not answered yet.
    fn pending_offer(&self) -> Option<offer::Offer> {
        let id = self.choice.as_str();
        let layer = self.layers.iter().find(|l| l.id == id)?;
        let offer = if let Some(fork) = leila::line(id) {
            // only when its engine is here already: a first build takes the newest release anyway
            let newest = if leila::is(id) {
                self.leila.as_ref()
            } else {
                self.vodka.as_ref()
            };
            let r = newest.filter(|r| self.present(layer) && fork.due(&self.root, r))?;
            offer::Offer {
                key: fork.offer_key(r),
                name: format!("{} {}", fork.name, r.version.text()),
                from: layer.label.to_string(),
                fork: Some(fork.name),
                card: id.to_string(),
            }
        } else if id.starts_with("cnf-")
            && !id.starts_with("cnf-vodka")
            && !id.starts_with("cnf-sniff")
        {
            let r = self
                .releases
                .iter()
                .filter(|r| r.version.is_final())
                .max_by_key(|r| r.version)?;
            if larp::of(&self.releases, id).is_some_and(|mine| mine.version >= r.version) {
                return None;
            }
            let end = if id.ends_with("-x") { "-x" } else { "-s" };
            let card = format!("{}{end}", r.version.folder());
            self.layers.iter().find(|l| l.id == card)?;
            offer::Offer {
                key: offer::larp_key(r),
                name: format!("LarpCity {}", r.version.text()),
                from: layer.label.to_string(),
                fork: None,
                card,
            }
        } else {
            return None;
        };
        (offer::choice(&self.root, &offer.key).is_none() && !self.offer_later.contains(&offer.key)).then_some(offer)
    }

    /// Play: a new stable release is asked about first (once), then the chosen card starts.
    fn play(&mut self) {
        if let Some(o) = self.pending_offer() {
            (self.offer, self.offer_at) = (Some(o), self.clock);
            return;
        }
        self.play_saves();
    }

    /// The save Play asks about first: one on this PC that is ahead of the chosen build's (follow.rs). Only a build
    /// of PlayVice's own that has a save is asked about: one without a save takes the furthest by itself at its
    /// start, and an install of the player's own is never written to. `Always` asks only about what does not come
    /// by itself: a save that was kept or copied, and one that is larger under a lower number.
    fn pending_save(&self) -> Option<SaveOffer> {
        let id = self.choice.as_str();
        if self.follow == follow::Mode::Never || !layers::larp_like(id) || installs::of(&self.installs, id).is_some() {
            return None;
        }
        let own = self.card_data();
        let mine = saves::mark(&saves::title_dir(&own))?;
        let places = self.places();
        let (place, theirs) = follow::newest(&places, &own, Some(&mine), false)?;
        let quiet = follow::unasked(place, &theirs, Some(&mine));
        if self.follow == follow::Mode::Always && quiet {
            return None;
        }
        let folder = self.shared_name();
        // the line of an answer: as it always was for another build's higher number, one of its own kind for the rest
        let key = if quiet { format!("save {folder} {}", theirs.count) } else { format!("larger {folder} {}-{}", theirs.count, theirs.bytes) };
        let offer = SaveOffer { key, from: place.name.clone(), title: place.title.clone(), to: self.data_label(&folder), theirs, mine };
        (offer::choice(&self.root, &offer.key).is_none()).then_some(offer)
    }

    /// Play, after the question about a release: a save that is further on another build is asked about, then the
    /// chosen card starts.
    fn play_saves(&mut self) {
        if let Some(o) = self.pending_save() {
            (self.save_offer, self.save_at) = (Some(o), self.clock);
            return;
        }
        self.play_now();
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
            self.shared.lock().unwrap().status = format!("The save of {} was not brought here, and nothing was started. {e}", o.from);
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

    fn play_now(&mut self) {
        let Some(game_dir) = game_folder(Path::new(self.game_text.trim())) else {
            self.shared.lock().unwrap().status = format!("No {} in that folder. Pick the folder of your own copy of the game.", layers::GAME_EXE);
            return;
        };
        if let Some(unit) = run::other_game_running() {
            self.shared.lock().unwrap().status = format!("Another game or test run is going ({unit}). Close it first.");
            return;
        }
        self.game_text = game_dir.display().to_string();
        self.cfg.set("game_dir", &self.game_text);
        self.cfg.set("last", &self.choice);
        // a build that needs tools this PC does not have: asked about first, and installed after a yes
        let needs = self.play_needs();
        if !needs.is_empty() {
            (self.tools_offer, self.tools_at) = (Some(needs), self.clock);
            return;
        }
        let ctx = self.ctx(game_dir);
        let id = self.choice.clone();
        let Some(layer) = self.layers.iter().find(|l| l.id == id).cloned() else {
            return;
        };
        let label = layer.label;
        {
            let mut s = self.shared.lock().unwrap();
            s.busy = true;
            s.stop = false;
            s.status = format!("Starting {label}...");
        }
        let (shared, copies) = (self.shared.clone(), self.copies.clone());
        std::thread::spawn(move || {
            let result = worker(&ctx, &layer, &shared);
            // what the game saved is copied at once, not at the next start
            if let Some(place) = copies {
                copy_saves(&ctx.root, &place, &shared);
            }
            let mut s = shared.lock().unwrap();
            s.busy = false;
            s.tail = false;
            s.status = match result {
                Ok(msg) => msg,
                Err(e) => format!("Stopped: {e}"),
            };
        });
    }
}

/// Copies the saves that changed (copies.rs) and keeps what came of it for the Saves tab. A failure is also said
/// in the status line, unless something is going on.
fn copy_saves(root: &Path, place: &Path, shared: &Arc<Mutex<Shared>>) {
    let done = copies::keep(root, place);
    let mut s = shared.lock().unwrap();
    if let (Err(e), false) = (&done, s.busy) {
        s.status = format!("Your saves were not copied to {}: {e}", place.display());
    }
    s.copies_note = Some(done.map(|_| ()));
}

enum Ran {
    Stopped,
    /// The game's program or its window was gone while the rest of its start lingered: ended here.
    Closed,
    Code(Option<i32>),
}

/// Starts one step and waits for its end, or for Stop.
fn run_step(ctx: &Ctx, id: &str, st: &layers::Step, shared: &Arc<Mutex<Shared>>, status: String) -> Result<Ran, String> {
    let log = run::log_path(&ctx.root, id);
    {
        let mut s = shared.lock().unwrap();
        s.status = status;
        s.log = Some(log.clone());
    }
    let mut started = run::start(ctx, id, st, &log)?;
    // the game itself (not a preparation step) of a LarpCity card: the touchpad click as larp's first-person key
    let key = ctx.cnf.touchpad && id.starts_with("cnf-") && !st.headless && st.marker.is_none();
    #[cfg(target_os = "linux")]
    let _key = key.then(touchpad::Running::start);
    #[cfg(not(target_os = "linux"))]
    let _ = key;
    // Linux: the game is over when its program or its gamescope window is gone, also while something of the start
    // lingers (Alt+F4 ends gamescope, and what was left kept the start "playing" until Stop). Looked at each second;
    // gone for four seconds, after it was there, ends the start as Stop does.
    let mut watch: Vec<(String, bool)> = match (&st.watch, &started.unit) {
        (Some(program), Some(_)) => [Some(program.clone()), ctx.gamescope.then(|| "gamescope".to_string())].into_iter().flatten().map(|n| (n, false)).collect(),
        _ => Vec::new(),
    };
    let (mut looked, mut gone) = (std::time::Instant::now(), None::<std::time::Instant>);
    loop {
        if shared.lock().unwrap().stop {
            run::stop(&mut started);
            let _ = started.child.wait();
            return Ok(Ran::Stopped);
        }
        match started.child.try_wait() {
            Ok(Some(status)) => return Ok(Ran::Code(started.code(status))),
            Ok(None) => std::thread::sleep(Duration::from_millis(300)),
            Err(e) => return Err(e.to_string()),
        }
        if let (false, Some(unit), true) = (watch.is_empty(), &started.unit, looked.elapsed() >= Duration::from_secs(1)) {
            looked = std::time::Instant::now();
            let names: Vec<&str> = watch.iter().map(|(n, _)| n.as_str()).collect();
            if let Some(there) = run::runs_in(unit, &names) {
                let mut missing = false;
                for ((_, seen), now) in watch.iter_mut().zip(there) {
                    missing |= *seen && !now;
                    *seen |= now;
                }
                gone = if missing { gone.or(Some(looked)) } else { None };
                if gone.is_some_and(|t| t.elapsed() >= Duration::from_secs(4)) {
                    run::stop(&mut started);
                    let _ = started.child.wait();
                    return Ok(Ran::Closed);
                }
            }
        }
    }
}

/// A layer that is not in the package yet is built from its source first (once). Then the steps of its start, one
/// after the other; the last is the game.
/// Before the game starts: what follows the player to this build (follow.rs). Its first cache, as a copy of the
/// cache of the build of its line that was played last; and the save that is furthest on this PC, for a build that
/// had none when Play was pressed, or for every build when the player chose "always". Gives what to say after
/// "Playing ...", or None when Stop ended the copy.
fn follow_in(ctx: &Ctx, id: &str, own: &Path, had_save: bool, shared: &Arc<Mutex<Shared>>) -> Option<String> {
    let say = |text: String| shared.lock().unwrap().status = text;
    let gb = |bytes: u64| format!("{} GB", (bytes + (1 << 29)) >> 30);
    let mut note = String::new();
    if !follow::has_cache(own) {
        if let Some(from) = follow::pipelines_from(&ctx.places, own, follow::Line::of(id)) {
            let cache = from.root.join("cache");
            say(format!("Looking at the pipelines of {}...", from.name));
            let need = follow::size(&cache);
            // room for the copy, and some left for what the game writes
            if system::free_gib(&ctx.root).is_some_and(|free| free < (need >> 30) + 10) {
                note = format!(" No room to copy the pipelines of {} ({}): this build makes its own.", from.name, gb(need));
            } else {
                say(format!("Copying the pipelines of {} for this build (once, {})...", from.name, gb(need)));
                match follow::copy_cache(&cache, own, &|| shared.lock().unwrap().stop) {
                    Ok(true) => note = format!(" It has the pipelines of {}.", from.name),
                    Ok(false) => return None,
                    Err(e) => note = format!(" The pipelines of {} were not copied ({e}): this build makes its own.", from.name),
                }
            }
        }
    }
    if ctx.follow != follow::Mode::Never && (!had_save || ctx.follow == follow::Mode::Always) {
        let title = saves::title_dir(own);
        let mine = saves::mark(&title);
        if let Some((from, _)) = follow::newest(&ctx.places, own, mine.as_ref(), true) {
            match saves::import(&from.title, &title, &own.join("save-backups")) {
                Ok(_) => note.push_str(&format!(" Your newest save came along ({}).", from.name)),
                Err(e) => note.push_str(&format!(" The save of {} was not brought here: {e}", from.name)),
            }
        }
    }
    Some(note)
}

fn worker(ctx: &Ctx, layer: &layers::Layer, shared: &Arc<Mutex<Shared>>) -> Result<String, String> {
    let id = layer.id;
    std::fs::create_dir_all(ctx.root.join("data").join("logs")).map_err(|e| e.to_string())?;
    // what follows the player to this build (follow.rs): a build of PlayVice's own, and whether it had a save when
    // Play was pressed
    let folder = run::shared_data(id).unwrap_or(id);
    let own = (layers::larp_like(id) && installs::of(&ctx.installs, id).is_none()).then(|| ctx.data(folder));
    let had_save = own.as_ref().is_some_and(|o| saves::mark(&saves::title_dir(o)).is_some());
    let file = ctx.layers().join(layer.file_on(ctx.os, ctx.gpu.vendor));
    // Leila: an engine that is here already (a Leila install's) is as good as one built here
    let file = leila::bin(&ctx.root, &ctx.installs).filter(|_| leila::is(id)).map(|b| b.join("leila.exe")).unwrap_or(file);
    if !file.is_file() && installs::is(id) {
        return Err(format!("{} is not there any more. Was the install moved or removed?", file.display()));
    }
    // a release's card that was built from another commit than the release's is built again (on the day v1.3.1
    // came out, larp's own site still named an older commit for that tag)
    let stale = larp::of(&ctx.releases, id).is_some_and(|r| layers::built_commit(&ctx.layers().join(r.version.folder())).is_some_and(|c| c != r.commit));
    if !file.is_file() || stale {
        let st = layers::build_step(ctx, id).ok_or_else(|| format!("{} is not on this PC, and PlayVice could not write the scripts that build it.", layer.label))?;
        let status = if st.window {
            format!("Building {}: a window has opened for it. It asks before it installs anything; answer there.", layer.label)
        } else {
            format!("Building {} from its source{} (once; this takes a while)...", layer.label, ctx.work.as_ref().map(|w| format!(" in {}", w.display())).unwrap_or_default())
        };
        shared.lock().unwrap().tail = !st.window;
        mods::keep(&ctx.root, folder)?;
        let ran = run_step(ctx, id, &st, shared, status);
        let _ = mods::restore(&ctx.root, folder);
        shared.lock().unwrap().tail = false;
        match ran? {
            // (a build has no window to close: `Closed` does not come here)
            Ran::Stopped | Ran::Closed => return Ok("Stopped.".into()),
            Ran::Code(Some(0)) if file.is_file() => {}
            Ran::Code(_) if st.window => return Err(format!("the build of {} did not finish. Press Play again once what its window named is done", layer.label)),
            Ran::Code(c) => return Err(format!("the build of {} ended with code {c:?}; see the log", layer.label)),
        }
    }
    // Leila's card and Vodka's follow their releases: one after the engine that is here, which the player said yes to, is
    // built first, once. A build that does not end well leaves the engine that was there, and the game starts with it.
    if let Some((fork, r)) = ctx
        .follows(id)
        .filter(|(fork, r)| fork.wanted(&ctx.root, r))
    {
        if let Some(st) = layers::build_step(ctx, id) {
            fork.tried(&ctx.root, r);
            let name = format!("{} {}", fork.name, r.version.text());
            let status = if st.window {
                format!(
                    "{name} is out: a window has opened to build it. It asks before it installs anything; answer there."
                )
            } else {
                format!("{name} is out: building it from its source (once; this takes a while)...")
            };
            shared.lock().unwrap().tail = !st.window;
            let ran = mods::keep(&ctx.root, folder).and_then(|()| run_step(ctx, id, &st, shared, status));
            let _ = mods::restore(&ctx.root, folder);
            shared.lock().unwrap().tail = false;
            match ran {
                Ok(Ran::Stopped) => {
                    fork.untried(&ctx.root);
                    return Ok("Stopped.".into());
                }
                Ok(Ran::Code(Some(0))) if !fork.due(&ctx.root, r) => {}
                _ => {
                    shared.lock().unwrap().status = format!(
                        "{name} did not build (see the log): playing with the {} that is here.",
                        fork.name
                    )
                }
            }
        }
    }
    // VISE that a new version of the build left behind, and the mods folder where this build looks for it
    let mut mods_note = mods::restore(&ctx.root, folder).err().unwrap_or_default();
    if layers::larp_like(id) && !installs::is(id) && !ctx.cnf.mods_off.contains(folder) {
        if let Err(e) = mods::ready(ctx.os, &ctx.root, id, folder) {
            mods_note = format!("{mods_note} The mods are not loaded in this start: {e}.");
        }
    }
    let steps = layers::plan(ctx, id)?;
    let count = steps.len();
    let mut last_code = None;
    for (n, st) in steps.iter().enumerate() {
        if let Some((file, value)) = &st.marker {
            if std::fs::read_to_string(file).ok().as_deref() == Some(value.as_str()) {
                continue;
            }
        }
        let mut ok = false;
        // the game is next: the pipelines and the save that follow the player come here first
        let mut note = String::new();
        if let (Some(own), true) = (&own, n + 1 == count) {
            match follow_in(ctx, id, own, had_save, shared) {
                Some(said) => note = said,
                None => return Ok("Stopped.".into()),
            }
        }
        if n + 1 == count && !mods_note.is_empty() {
            note = format!("{note} {}", mods_note.trim());
        }
        // PlayVice's own choices go into the layer's settings file, where its menu can change them
        if let Some((ini, defaults)) = st.defaults.as_ref().filter(|(_, d)| !d.is_empty()) {
            layers::write_defaults(ini, defaults);
        }
        // the switch AS ITS MAKERS SET IT: a build that started with it stays without PlayVice's choices
        if let Some((ini, _)) = st.defaults.as_ref().filter(|(ini, _)| ctx.cnf.makers && ini.is_file()) {
            let _ = layers::settle_defaults(ini, layers::OURS.iter().map(|k| k.to_string()));
        }
        for attempt in 1..=st.tries.max(1) {
            if shared.lock().unwrap().stop {
                return Ok("Stopped.".into());
            }
            let status = if attempt > 1 { format!("{} (try {attempt} of {})", st.label, st.tries) } else if n + 1 == count { format!("Playing {}.{note}", st.label) } else { format!("{}...", st.label) };
            let game = n + 1 == count;
            if game {
                shared.lock().unwrap().playing = Some(std::time::Instant::now());
            }
            let ran = run_step(ctx, id, st, shared, status);
            if game {
                shared.lock().unwrap().playing = None;
            }
            let code = match ran? {
                Ran::Stopped => return Ok("Stopped.".into()),
                // its window was closed: the game has ended
                Ran::Closed => Some(0),
                Ran::Code(c) => c,
            };
            last_code = code;
            if code == Some(0) {
                ok = true;
                break;
            }
        }
        if ok {
            if let Some((file, value)) = &st.marker {
                let _ = std::fs::write(file, value);
            }
        } else if st.required && n + 1 < count {
            return Err(format!("{} ended with code {:?}; see the log", st.label, last_code));
        }
    }
    let said: String = match last_code {
        Some(0) | None => "The game has ended.".into(),
        Some(c) => format!("The game ended with code {c}; see the log."),
    };
    Ok(said)
}

/// The last line of a log that says something (a build's progress), cut to fit the window.
fn last_line(log: &Path) -> Option<String> {
    let text = std::fs::read(log).ok()?;
    let text = String::from_utf8_lossy(&text[text.len().saturating_sub(4096)..]).into_owned();
    let line = text.lines().rev().map(str::trim).find(|l| !l.is_empty())?;
    Some(line.chars().take(120).collect())
}

fn open_folder(dir: &Path) {
    let _ = std::fs::create_dir_all(dir);
    let mut cmd = std::process::Command::new(if cfg!(windows) { "explorer" } else { "xdg-open" });
    let _ = cmd.arg(dir).spawn();
}

impl App {
    fn system_pills(&self) -> Vec<(String, egui::Color32)> {
        let mut v = vec![(if self.os == Os::Linux { "LINUX" } else { "WINDOWS" }.to_string(), theme::SUCCESS)];
        let card = match self.gpu.vendor {
            Vendor::Nvidia => theme::NVIDIA,
            Vendor::Amd => theme::AMD,
            Vendor::Other => theme::MUTED,
        };
        v.push((self.gpu.name.to_uppercase(), card));
        if self.os == Os::Linux {
            match &self.proton {
                Some(p) => v.push((p.shown().to_uppercase(), theme::accent())),
                None => v.push(("NO PROTON".into(), theme::WARN)),
            }
        }
        v
    }

    /// The chips on a fork's card: whose it is, which card maker it is made for, and what stands in its way here.
    fn chips(&self, l: &layers::Layer, present: bool) -> Vec<(String, egui::Color32)> {
        if larp::of(&self.releases, l.id).is_some() {
            let mut v = vec![
                ("NEW FROM LARP".to_string(), theme::gold()),
                ("ANY CARD".to_string(), theme::MUTED),
            ];
            v.push(if present {
                ("BUILT".to_string(), theme::SUCCESS)
            } else if self.buildable() {
                ("BUILDS ON FIRST PLAY".to_string(), theme::accent())
            } else {
                ("NOT IN PACKAGE".to_string(), theme::WARN)
            });
            return v;
        }
        if installs::is(l.id) {
            let mut v = vec![
                ("YOUR INSTALL".to_string(), theme::accent()),
                ("USED WHERE IT STANDS".to_string(), theme::MUTED),
            ];
            if !present {
                v.push(("NOT FOUND".into(), theme::WARN));
            }
            return v;
        }
        let own = self.forks.iter().any(|f| f.own && f.id == l.id);
        let mut v = vec![if own {
            ("YOURS".to_string(), theme::SUCCESS)
        } else {
            ("STOCK".to_string(), theme::accent())
        }];
        match l.made_for {
            Some(Vendor::Nvidia) => v.push(("NVIDIA".into(), theme::NVIDIA)),
            Some(Vendor::Amd) => v.push(("AMD".into(), theme::AMD)),
            _ => v.push(("ANY CARD".into(), theme::MUTED)),
        }
        if !present && self.buildable() {
            v.push(("BUILDS ON FIRST PLAY".into(), theme::accent()));
        } else if !present {
            v.push(("NOT IN PACKAGE".into(), theme::WARN));
        } else if l.made_for.is_some_and(|m| m != self.gpu.vendor && self.gpu.vendor != Vendor::Other) {
            v.push(("NOT YOUR CARD".into(), theme::WARN));
        }
        v
    }
}

impl App {
    /// The cards the Library shows, in its order: those of this system, the ones made for another card than this
    /// PC's last.
    fn listed(&self) -> Vec<layers::Layer> {
        let other_card = |l: &layers::Layer| l.made_for.is_some_and(|m| m != self.gpu.vendor && self.gpu.vendor != Vendor::Other);
        let mut v: Vec<layers::Layer> = self.layers.iter().filter(|l| installs::is(l.id) || if self.os == Os::Linux { l.linux } else { l.windows }).cloned().collect();
        // the player's own installs first: they are ready
        v.sort_by_key(|l| (!installs::is(l.id), other_card(l)));
        v
    }

    /// The data folder the chosen card writes to (two consoles of one card share it): its name and its place.
    fn shared_name(&self) -> String {
        self.folder_of(&self.choice)
    }

    fn card_data(&self) -> PathBuf {
        self.data_of(&self.choice)
    }

    /// The name of the data folder a card writes to: an install's own name, or the folder in data/.
    fn folder_of(&self, id: &str) -> String {
        match installs::of(&self.installs, id) {
            Some(a) => a.stem.clone(),
            None => run::shared_data(id).unwrap_or(id).to_string(),
        }
    }

    /// Where a card keeps what it writes (its `data` and `cache` are in it): the folder in data/, or for an install
    /// of the player's own that install's folder.
    fn data_of(&self, id: &str) -> PathBuf {
        match installs::of(&self.installs, id) {
            Some(a) => a.root.clone(),
            None => self.root.join("data").join(self.folder_of(id)),
        }
    }

    /// Where an import puts the saves it replaces. Never inside an install of the player's own.
    fn save_backups(&self) -> PathBuf {
        match installs::of(&self.installs, &self.choice) {
            Some(a) => self.root.join("data").join(&a.stem).join("save-backups"),
            None => self.card_data().join("save-backups"),
        }
    }

    /// The cards that write to the chosen card's data folder (its two consoles).
    fn card_ids(&self) -> Vec<&'static str> {
        let folder = self.shared_name();
        self.layers.iter().filter(|l| self.folder_of(l.id) == folder).map(|l| l.id).collect()
    }

    /// While something runs: the newest line of its log, once a second.
    fn refresh_live(&mut self, busy: bool) {
        if !busy {
            self.live = None;
            return;
        }
        if self.live_at.is_some_and(|t| t.elapsed() < Duration::from_secs(1)) {
            return;
        }
        self.live_at = Some(std::time::Instant::now());
        self.live = perf::logs(&self.root, &self.shared_name(), &self.card_ids()).first().and_then(|l| perf::live(l));
    }

    /// The chosen card's last session that says enough. Its logs are read beside the window's work, again every
    /// half minute while something asks: what is given is what was found last.
    fn last_session(&self) -> Option<perf::Session> {
        let key = self.shared_name();
        let mut seen = self.session.lock().unwrap();
        if seen.key != key || seen.at.is_none_or(|t| t.elapsed() > Duration::from_secs(30)) {
            if seen.key != key {
                seen.value = None;
            }
            seen.key = key.clone();
            seen.at = Some(std::time::Instant::now());
            if self.shot.is_some() {
                seen.value = perf::last_session(&self.root, &key, &self.card_ids());
            } else {
                let (root, ids, shared) = (self.root.clone(), self.card_ids(), self.session.clone());
                std::thread::spawn(move || {
                    let found = perf::last_session(&root, &key, &ids);
                    let mut seen = shared.lock().unwrap();
                    if seen.key == key {
                        seen.value = found;
                    }
                });
            }
        }
        seen.value.clone()
    }

    /// Opens the check of this PC, with what is true now.
    fn open_check(&mut self) {
        self.free_gib = system::free_gib(&self.root);
        self.have_at = None;
        (self.checking, self.check_at) = (true, self.clock);
    }

    /// Goes to a page (and a section of the settings): its parts come in from now.
    fn go(&mut self, page: theme::Nav, tab: Option<usize>) {
        if self.page != page || tab.is_some_and(|t| t != self.tab) {
            self.shown_at = self.clock;
        }
        self.page = page;
        if let Some(t) = tab {
            self.tab = t;
        }
        self.confirm = None;
    }

    /// What this PC has of what a start needs: for each thing whether it is good, worth knowing or in the way,
    /// its name, and what was found.
    fn checks(&self, found: bool) -> Vec<(theme::Tone, &'static str, String)> {
        use theme::Tone::{Bad, Good, Warn};
        let mut v = Vec::new();
        let card = &self.gpu.name;
        v.push(match (self.gpu.vendor, self.gpu.mem_mib) {
            (Vendor::Other, _) => (Warn, "Graphics card", format!("{card}: not an NVIDIA or an AMD card. LarpCity is made for those two and may not start on this one.")),
            (_, Some(m)) if m < 7000 => (Warn, "Graphics card", format!("{card}, {:.0} GB of video memory: little for this game. Use the Series S profile and, if it still stutters, Weak graphics card (Settings, Game).", m as f64 / 1024.0)),
            (_, Some(m)) => (Good, "Graphics card", format!("{card}, {:.0} GB of video memory.", m as f64 / 1024.0)),
            (_, None) => (Good, "Graphics card", format!("{card}.")),
        });
        if let Some(kib) = self.ram_kib {
            let gb = (kib as f64 / (1024.0 * 1024.0)).ceil() as u64;
            let gb = gb + gb % 2;
            v.push(if gb < 16 { (Warn, "Memory", format!("{gb} GB: the game wants 16 GB or more. Expect long loads and stutter.")) } else { (Good, "Memory", format!("{gb} GB.")) });
        }
        v.push((Good, "Processor", format!("{}: {} cores, {} threads.", if self.cpu.name.is_empty() { "Found" } else { &self.cpu.name }, self.cpu.cores.len(), self.cpu.threads())));
        v.push(if found {
            (Good, "Game folder", format!("{} found in {}.", layers::GAME_EXE, self.game_text.trim()))
        } else {
            (Bad, "Game folder", format!("Not picked yet: the folder of your own copy of the game, with {} in it (Settings, Game).", layers::GAME_EXE))
        });
        match self.layers.iter().find(|l| l.id == self.choice) {
            None => v.push((Bad, "Build", "None chosen: pick one in the Library.".to_string())),
            Some(l) if self.has(l) => {
                let other = l.made_for.is_some_and(|m| m != self.gpu.vendor && self.gpu.vendor != Vendor::Other);
                v.push(if other { (Warn, "Build", format!("{} is on this PC, but it is made for another maker's graphics card.", l.label)) } else { (Good, "Build", format!("{} is on this PC and ready.", l.label)) });
            }
            Some(l) if installs::is(l.id) => v.push((Bad, "Build", format!("{} is not where it was: {}. Was the install moved or removed?", l.label, l.file))),
            Some(l) if self.buildable() => v.push((Warn, "Build", format!("{} is not built yet: the first Play builds it on this PC, once. That takes a while.", l.label))),
            Some(l) => v.push((Bad, "Build", format!("{} is not in this package, and the scripts that build it are missing.", l.label))),
        }
        if self.os == Os::Linux {
            v.push(match &self.proton {
                Some(p) => (Good, "Proton", format!("{} found.", p.shown())),
                None => (Bad, "Proton", "Not found: install Proton Experimental in Steam (Library, then Tools).".to_string()),
            });
            v.push(if self.have_gamescope { (Good, "gamescope", "Installed: the game gets a window of its own.".to_string()) } else { (Warn, "gamescope", "Not installed: the game runs without its own window manager. It still starts.".to_string()) });
            v.push(if self.have_bwrap { (Good, "Sandbox", "bubblewrap is installed: the game can run closed off from the network and your home folder.".to_string()) } else { (Warn, "Sandbox", "bubblewrap is not installed: games run without the sandbox.".to_string()) });
        } else {
            v.push(if self.vc_runtime {
                (Good, "Visual C++ runtime", "Installed.".to_string())
            } else {
                (Bad, "Visual C++ runtime", "Not installed: get Microsoft's Visual C++ Redistributable (x64) from https://aka.ms/vc14/vc_redist.x64.exe".to_string())
            });
        }
        if let Some(None) = self.heap() {
            v.push((Warn, "NVIDIA shader heap", "Not set by PlayVice yet. Without it the game can crash after the loading screen: Settings, Game, NVIDIA has the button. Set it in the game's F10 menu already? Then this is fine.".to_string()));
        }
        if let Some(gb) = self.free_gib {
            let place = self.root.display();
            v.push(if gb < 30 { (Warn, "Free space", format!("{gb} GB free where PlayVice is ({place}): a build with its shader caches wants about 30 GB.")) } else { (Good, "Free space", format!("{gb} GB free where PlayVice is ({place}).")) });
        }
        let said = self.shared.lock().unwrap().update_note.clone();
        v.push(match (&self.update_from, said) {
            (None, _) => (Warn, "Updates", "No update address is set: this PlayVice stays as it is.".to_string()),
            (Some(_), Some(note)) if note.starts_with("Not ") || note.contains("could not") || note.contains("failed") => (Warn, "Updates", note),
            (Some(_), Some(note)) => (Good, "Updates", note),
            (Some(from), None) => (Good, "Updates", format!("A start looks for a newer PlayVice at {from}.")),
        });
        v
    }

    /// The chosen card's settings file is read when the card changes, when larp's menu wrote it and, while there is
    /// none yet, once a second.
    fn refresh_ini(&mut self) {
        let shared = self.shared_name();
        let due = self.ini_at.is_none_or(|t| t.elapsed() > Duration::from_secs(1));
        if shared == self.ini_for && !due {
            return;
        }
        self.ini_at = Some(std::time::Instant::now());
        if shared != self.ini_for || self.ini.as_ref().is_none_or(|f| f.stale()) {
            self.ini = if layers::larp_like(&self.choice) { larpini::File::load(&saves::title_dir(&self.card_data()).join("settings.ini")) } else { None };
            self.ini_for = shared;
        }
    }

    /// A pick of the settings page or the quick settings: one line of the card's settings file.
    fn set_opt(&mut self, key: &str, value: &str) {
        if let Some(Err(e)) = self.ini.as_mut().map(|f| f.set(key, value)) {
            self.shared.lock().unwrap().status = format!("Not saved. {e}");
        }
    }

    /// The folder with the chosen build's program: an install's own, Leila's engine wherever it is, or the one in
    /// layers/.
    pub(crate) fn card_bin(&self) -> PathBuf {
        let id = &self.choice;
        match installs::of(&self.installs, id) {
            Some(a) => a.root.join("bin"),
            None => leila::bin(&self.root, &self.installs).filter(|_| leila::is(id)).unwrap_or_else(|| self.root.join("layers").join(self.shared_name()).join("bin")),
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
        self.mods_seen = ModsSeen { at: Some(std::time::Instant::now()), list: mods::list(&dir), scripts: mods::scripts(&dir), vise: mods::vise(&self.card_bin()), said: said.unwrap_or_default(), key };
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
                let weak = if self.weak { " \"Weak graphics card\" (Settings, Game) is on and still wins over some of them." } else { "" };
                format!("{} changed: the graphics are as {who} starts them now.{weak} UNDO puts yours back.", count(n))
            }
            Err(e) => format!("Not changed. {e}"),
        };
        self.shared.lock().unwrap().status = said;
    }

    /// The three lists of the ABOUT panel for a fork of the lists: from its line and, once built, its build record.
    fn fork_about(&self, f: &layers::Fork, l: &layers::Layer) -> [Vec<String>; 3] {
        let record = std::fs::read_to_string(self.root.join("layers").join(l.file)).unwrap_or_default();
        let field = |k: &str| record.lines().find_map(|x| x.strip_prefix(k)?.strip_prefix(':')).map(|v| v.trim().to_string()).unwrap_or_default();
        let (what, lab) = match f.note.split_once("Lab: ") {
            Some((a, b)) => (a.trim().trim_end_matches('.').to_string(), Some(b.trim().trim_end_matches('.').to_string())),
            None => (f.note.trim().trim_end_matches('.').to_string(), None),
        };
        let mut build = vec![format!("{}, unchanged: {}", f.name, f.address)];
        if record.is_empty() {
            let version = if f.commit.is_empty() { "its newest version".to_string() } else { format!("the version checked here ({})", &f.commit[..f.commit.len().min(7)]) };
            let boxed = if self.os == Os::Linux { ", in a closed box without your home folder" } else { "" };
            build.push(format!("Not built yet. Your first Play downloads its source at {version} and builds it on this PC{boxed}: a few minutes, once."));
        } else {
            let commit = field("commit");
            build.push(format!("Built on this PC on {} from its source of {} ({}).", field("built"), field("commit date"), &commit[..commit.len().min(7)]));
            build.push(format!("Started with its own \"{} {}\".", field("exe"), if field("start") == "play" { "play <game>" } else { "run <game> --execute" }));
        }
        let mut performance = Vec::new();
        if let Some(lab) = lab {
            performance.push(format!("PortWatch Lab, 6 Dec 2026 (its testers' own PCs): {lab}."));
        }
        performance.push("Not measured by PlayVice's maker yet.".to_string());
        let mut needs = Vec::new();
        if !what.is_empty() {
            let mut c = what.chars();
            needs.push(c.next().map(|x| x.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default() + ".");
        }
        needs.push(match l.made_for {
            Some(Vendor::Nvidia) => "Made for NVIDIA cards.",
            Some(Vendor::Amd) => "Made for AMD cards.",
            _ => "For NVIDIA and AMD cards, by its own description.",
        }.to_string());
        if !l.windows {
            needs.push("Linux only.".to_string());
        }
        needs.push(if self.os == Os::Linux {
            "Building it needs Rust, clang and bubblewrap (launcher/install.sh checks them) and about 1.5 GB of disk."
        } else {
            "Building it needs Git, Rust and Visual Studio's C++ Build Tools (PlayVice offers to install them) and about 1.5 GB of disk."
        }.to_string());
        [build, performance, needs]
    }

    /// What the chosen fork is, how fast it runs and what it needs.
    fn about(&self, ui: &mut egui::Ui, l: &layers::Layer) {
        use egui::{Sense, pos2, vec2};
        let own: [Vec<String>; 3];
        let lists: [Vec<&str>; 3] = if let Some(inf) = info::of(l.id) {
            [inf.build.to_vec(), inf.performance.to_vec(), inf.needs.to_vec()]
        } else if let Some(f) = self.forks.iter().find(|f| f.id == l.id) {
            own = self.fork_about(f, l);
            [0, 1, 2].map(|i| own[i].iter().map(String::as_str).collect())
        } else {
            return;
        };
        theme::glass().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 6.0;
            let sections = [
                ("BUILD", theme::accent(), &lists[0]),
                ("PERFORMANCE", theme::accent(), &lists[1]),
                ("REQUIREMENTS", theme::SUCCESS, &lists[2]),
            ];
            let show =
                |ui: &mut egui::Ui, (title, colour, lines): (&str, egui::Color32, &Vec<&str>)| {
                    ui.label(
                        egui::RichText::new(title)
                            .font(theme::display(18.0))
                            .color(colour),
                    );
                    let (bar, _) =
                        ui.allocate_exact_size(vec2(ui.available_width(), 3.0), Sense::hover());
                    ui.painter().hline(
                        bar.x_range(),
                        bar.top(),
                        egui::Stroke::new(1.0, colour.gamma_multiply(0.35)),
                    );
                    for line in lines {
                        ui.horizontal_top(|ui| {
                            ui.spacing_mut().item_spacing.x = 7.0;
                            let (r, _) = ui.allocate_exact_size(vec2(6.0, 19.0), Sense::hover());
                            ui.painter().circle_filled(
                                pos2(r.center().x, r.top() + 10.0),
                                2.2,
                                colour,
                            );
                            ui.add(
                                egui::Label::new(
                                    egui::RichText::new(*line)
                                        .font(theme::body(14.0))
                                        .line_height(Some(19.5))
                                        .color(theme::INK),
                                )
                                .wrap(),
                            );
                        });
                    }
                };
            if ui.available_width() > 720.0 {
                ui.spacing_mut().item_spacing.x = 28.0;
                ui.columns(3, |cols| {
                    for (c, sec) in cols.iter_mut().zip(sections) {
                        c.spacing_mut().item_spacing.y = 6.0;
                        show(c, sec);
                    }
                });
            } else {
                for sec in sections {
                    show(ui, sec);
                    ui.add_space(8.0);
                }
            }
        });
    }

    /// The game's folder and, on Linux, how it is started.
    fn game_panel(&mut self, ui: &mut egui::Ui, busy: bool, found: bool) {
        use egui::{Sense, vec2};
        let shown = theme::glass().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 8.0;
            theme::caption(ui, "GAME FOLDER");
            ui.horizontal(|ui| {
                let edit = egui::TextEdit::singleline(&mut self.game_text)
                    .desired_width(ui.available_width() - 136.0)
                    .margin(egui::Margin::symmetric(12, 8))
                    .hint_text("the folder with game_scarlett_master.exe");
                ui.add_enabled(!busy, edit);
                if theme::btn(ui, "BROWSE", vec2(100.0, 34.0), theme::Kind::Plain, !busy).clicked() {
                    if let Some(dir) = rfd::FileDialog::new().set_title("The folder with game_scarlett_master.exe").pick_folder() {
                        self.game_text = game_folder(&dir).unwrap_or(dir).display().to_string();
                    }
                }
            });
            let (dot, text) = if found {
                (theme::SUCCESS, format!("{} found", layers::GAME_EXE))
            } else {
                (theme::WARN, format!("Pick the folder of your own copy of the game (with {}).", layers::GAME_EXE))
            };
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                let (r, _) = ui.allocate_exact_size(vec2(10.0, 20.0), Sense::hover());
                ui.painter().circle_filled(r.center(), 4.0, dot);
                ui.add(egui::Label::new(egui::RichText::new(text).color(theme::MUTED)).wrap());
            });
            if self.os == Os::Linux {
                ui.add_space(2.0);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing.x = 22.0;
                    if ui.add_enabled(self.have_bwrap && !busy, egui::Checkbox::new(&mut self.sandbox, "Closed sandbox (no network, home folder hidden)")).changed() {
                        self.cfg.set("sandbox", if self.sandbox { "1" } else { "0" });
                    }
                    if ui.add_enabled(self.have_gamescope && !busy, egui::Checkbox::new(&mut self.gamescope, "gamescope window")).changed() {
                        self.cfg.set("gamescope", if self.gamescope { "1" } else { "0" });
                    }
                });
                if !self.have_bwrap {
                    ui.label(egui::RichText::new("bubblewrap is not installed: games run without the sandbox.").color(theme::MUTED));
                }
            }
        });
        winter::snow_cap(ui.painter(), shown.response.rect, 14.0, 5);
    }

    /// What was found of this PC, in one line.
    fn pc_line(&self) -> String {
        let mut text = format!("{}: {} cores, {} threads.", if self.cpu.name.is_empty() { "Processor" } else { &self.cpu.name }, self.cpu.cores.len(), self.cpu.threads());
        if let Some(kib) = self.ram_kib {
            // what the system can use is a little under what is fitted: the even number above it
            let gb = (kib as f64 / (1024.0 * 1024.0)).ceil() as u64;
            text.push_str(&format!(" Memory: {} GB.", gb + gb % 2));
        }
        match self.gpu.mem_mib {
            Some(mib) => text.push_str(&format!(" Card: {}, {:.0} GB.", self.gpu.name, mib as f64 / 1024.0)),
            None => text.push_str(&format!(" Card: {}.", self.gpu.name)),
        }
        text
    }

    /// What a start takes of this PC now, in sentences.
    fn share_lines(&self) -> Vec<String> {
        let share = self.share();
        let threads = self.cpu.threads().max(1);
        let mut v = Vec::new();
        v.push(match &share.cpus {
            None => format!("A game gets all {threads} processor threads."),
            Some(c) if self.os == Os::Linux => format!("A game sees and uses {} of the {threads} processor threads (processors {}).", c.len(), fit::ranges(c)),
            Some(c) => format!("A game is held to {} of the {threads} processor threads (processors {}).", c.len(), fit::ranges(c)),
        });
        v.push(if self.fit.auto {
            format!("A build takes {} of them, at the lowest priority: two stay free, and no more than one for every 3 GB of memory.", share.build_jobs)
        } else {
            format!("A build takes {} of them, at the lowest priority.", share.build_jobs)
        });
        if let Some(mb) = share.stream_budget {
            v.push(format!("LarpCity: a stream budget of {mb} MB (cnf_stream_budget in data/play.cfg)."));
        }
        v
    }

    /// THIS PC: what was found, and how much of it a start takes: fitted by PlayVice, or set here by hand.
    fn pc_panel(&mut self, ui: &mut egui::Ui, busy: bool) {
        let (cores, threads) = (self.cpu.cores.len().max(1), self.cpu.threads().max(1));
        let shown = theme::glass().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 8.0;
            theme::caption(ui, "THIS PC");
            ui.add(egui::Label::new(egui::RichText::new(self.pc_line()).color(theme::MUTED)).wrap());
            let mut changed = false;
            ui.add_enabled_ui(!busy, |ui| {
                let mut chosen = if self.fit.auto { 0 } else { 1 };
                ui.push_id("fit", |ui| theme::segmented(ui, 300.0, &["AUTOMATIC".to_string(), "BY HAND".to_string()], &mut chosen));
                changed |= (chosen == 0) != self.fit.auto;
                self.fit.auto = chosen == 0;
                if !self.fit.auto {
                    ui.spacing_mut().slider_width = 220.0;
                    egui::Grid::new("fit").num_columns(3).spacing([16.0, 8.0]).show(ui, |ui| {
                        ui.label("Cores for a game");
                        changed |= ui.add(egui::Slider::new(&mut self.fit.cores, 1..=cores)).changed();
                        if self.cpu.paired() {
                            changed |= ui.checkbox(&mut self.fit.every_thread, "every thread of each core").changed();
                        }
                        ui.end_row();
                        ui.label("Threads for a build");
                        changed |= ui.add(egui::Slider::new(&mut self.fit.build_threads, 1..=threads)).changed();
                        ui.end_row();
                    });
                }
            });
            for line in self.share_lines() {
                ui.add(egui::Label::new(egui::RichText::new(line).color(theme::MUTED)).wrap());
            }
            // written when the mouse lets go of a slider, not with every step of it
            self.fit_unsaved |= changed;
            if self.fit_unsaved && !ui.input(|i| i.pointer.any_down()) {
                for (k, v) in self.fit.save() {
                    self.cfg.set(k, &v);
                }
                self.fit_unsaved = false;
            }
        });
        winter::snow_cap(ui.painter(), shown.response.rect, 14.0, 7);
    }

    /// The bar at the bottom: what is going on, and the folders with the logs and the saves.
    fn status_bar(&mut self, ui: &mut egui::Ui, busy: bool, status: &str, log: Option<&Path>, tail: bool) {
        use egui::{Align, Layout, Sense, vec2};
        let colour = if busy {
            theme::accent()
        } else if status.starts_with("Stopped")
            || status.starts_with("No ")
            || status.starts_with("Not ")
            || status.contains("ended with code")
            || status.starts_with("Another")
        {
            theme::WARN
        } else {
            theme::SUCCESS
        };
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            let (r, _) = ui.allocate_exact_size(vec2(12.0, 30.0), Sense::hover());
            ui.painter().circle_filled(r.center(), 5.0, colour);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if theme::btn(ui, "SAVES", vec2(84.0, 30.0), theme::Kind::Plain, true).clicked() {
                    open_folder(&self.root.join("data"));
                }
                if theme::btn(ui, "LOGS", vec2(84.0, 30.0), theme::Kind::Plain, true).clicked() {
                    open_folder(&self.root.join("data").join("logs"));
                }
                if theme::btn(ui, "COPY LOG", vec2(104.0, 30.0), theme::Kind::Plain, true).on_hover_text("Copies one text for somebody who helps you: PlayVice's version, your PC, the chosen card and the newest log, without your name. Paste it in a chat or an issue.").clicked() {
                    ui.ctx().copy_text(self.help_text(status));
                    let mut s = self.shared.lock().unwrap();
                    if !s.busy {
                        s.status = "Copied, without your name in it. Paste it where you ask for help.".to_string();
                    }
                }
                // the start that is going on, as the layer itself counts it
                if let Some(w) = self.live.filter(|_| busy) {
                    let mut text = format!("{:.0} FPS   {:.1} ms", w.fps, w.ms);
                    if let Some(slow) = w.slow_fps() {
                        text.push_str(&format!("   1% LOW {slow:.0}"));
                    }
                    ui.label(egui::RichText::new(text).font(theme::strong(14.5)).color(theme::accent())).on_hover_text("The layer's own count over the last five seconds, from its log. 1% LOW is the rate of the slowest frame in a hundred.");
                    ui.add_space(6.0);
                }
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    ui.add(egui::Label::new(egui::RichText::new(status).font(theme::strong(15.0)).color(theme::INK)).wrap());
                });
            });
        });
        if let Some(l) = log {
            let progress = if tail { last_line(l) } else { None };
            let text = match progress {
                Some(line) => format!("{line}\nLog: {}", l.display()),
                None => format!("Log: {}", l.display()),
            };
            ui.label(egui::RichText::new(text).small().color(theme::MUTED));
        }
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
        let dropped: Vec<PathBuf> = ctx.input(|i| i.raw.dropped_files.iter().map(|f| f.path().to_path_buf()).filter(|p| p.is_file()).collect());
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
        let shown = egui::Panel::left("rail").frame(side).exact_size(92.0).resizable(false).show_separator_line(false).show(ui, |ui| {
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

/// `PlayVice --print <layer>`: what a start would run, without running it (and without the window).
fn print_plan(id: &str) -> Result<(), String> {
    let app = App::new();
    let game_dir = game_folder(Path::new(app.game_text.trim())).ok_or("no game folder set (data/play.cfg game_dir=...)")?;
    let ctx = app.ctx(game_dir);
    println!("system: {:?}, card: {} ({:?}), proton: {:?}", ctx.os, ctx.gpu.name, ctx.gpu.vendor, ctx.proton.as_ref().map(|p| &p.dir));
    println!("sandbox: {}, gamescope: {}, repository: {:?}", ctx.sandbox, ctx.gamescope, ctx.source);
    println!("{}", app.pc_line());
    println!("fit: {}", if app.fit.auto { "automatic" } else { "by hand" });
    for line in app.share_lines() {
        println!("  {line}");
    }
    if id.starts_with("cnf-") {
        println!("LarpCity: weak-card preset {}, button icons {} (LARP_PROMPTS={})", if ctx.cnf.weak { "on" } else { "off" }, app.prompts.key(), ctx.cnf.prompts);
    }
    let layer = app.layers.iter().find(|l| l.id == id).ok_or(format!("no fork named {id}"))?;
    let mut steps = Vec::new();
    if !app.present(layer) {
        // not in the package: what would build it; the start itself is known once it is built
        println!("\n{} is not in the package yet.", layer.label);
        steps.push(layers::build_step(&ctx, id).ok_or("no repository to build it from (source= in data/play.cfg)")?);
    } else {
        // Leila's card and Vodka's follow their releases: one the player said yes to is built before the start (once)
        match ctx.follows(id).filter(|(fork, r)| fork.due(&ctx.root, r)) {
            Some((fork, r)) if fork.wanted(&ctx.root, r) => {
                println!(
                    "\n{0} {1} is out and you said yes to it: its build comes first, once (a failed one leaves the {0} that is here).",
                    fork.name,
                    r.version.text()
                );
                steps.extend(layers::build_step(&ctx, id));
            }
            Some((fork, r)) if offer::choice(&ctx.root, &fork.offer_key(r)).is_none() => println!(
                "\n{} {} is out: Play in the window asks whether to update (not answered yet).",
                fork.name,
                r.version.text()
            ),
            Some((fork, r)) => {
                println!("\n{} {} is out: skipped here.", fork.name, r.version.text())
            }
            None => {}
        }
        steps.extend(layers::plan(&ctx, id)?);
    }
    for st in steps {
        println!("\n# {} (marker: {:?}, tries {}, required {})", st.label, st.marker.as_ref().map(|m| &m.0), st.tries, st.required);
        for (k, v) in &st.env {
            println!("  {k}={v}");
        }
        println!("  {} {}", st.exe.display(), st.args.join(" "));
        // the command line as it would be started (built, not run)
        let started = match ctx.os {
            Os::Linux => format!("{:?}", run::describe(&ctx, id, &st)?),
            Os::Windows => match (&ctx.cpus, &st.via) {
                (Some(c), layers::Via::Proton) => format!("(the program itself, held to processors {})", fit::ranges(c)),
                _ => String::from("(the program itself)"),
            },
        };
        println!("  => {started}");
    }
    Ok(())
}

/// `PlayVice --build <layer>`: builds a layer that is not in the package yet from its source, in the terminal.
fn build_now(id: &str) -> Result<(), String> {
    let app = App::new();
    let layer = app.layers.iter().find(|l| l.id == id).ok_or(format!("no fork named {id}"))?;
    // the build needs no game folder
    let ctx = app.ctx(PathBuf::new());
    // Leila's card and Vodka's follow their releases: one after the engine that is here is built too
    let due = ctx.follows(id).filter(|(fork, r)| fork.due(&ctx.root, r));
    if app.present(layer) && due.is_none() {
        println!("{} is in the package already.", layer.label);
        return Ok(());
    }
    if let Some((fork, r)) = due {
        println!("{} {} is out: building it.", fork.name, r.version.text());
        fork.tried(&ctx.root, r);
    }
    let st = layers::build_step(&ctx, id).ok_or("no repository to build it from (source= in data/play.cfg, or a folder \"source\" in the package)")?;
    let status = std::process::Command::new(&st.exe)
        .args(&st.args)
        .envs(st.env.iter().cloned())
        .current_dir(&st.cwd)
        .status()
        .map_err(|e| e.to_string())?;
    let done = status.success()
        && app.present(layer)
        && due.is_none_or(|(fork, r)| {
            !fork.due(&ctx.root, r) && fork.built(&ctx.root).as_deref() == Some(r.commit.as_str())
        });
    if done {
        Ok(())
    } else {
        Err(format!(
            "the build of {} did not finish ({status})",
            layer.label
        ))
    }
}

/// What a LarpCity build recommends for this PC: larp's own `recommend` command (since v1.3.1: its table of what
/// players' reports say works best on a card of this kind and memory), started without a window as the game's
/// step is, with `recommend <game>` in the place of `run <game> --execute`. `apply` has it write its lines into
/// the build's settings. Gives what it printed.
fn recommend_run(mut ctx: layers::Ctx, id: &str, apply: bool) -> Result<String, String> {
    if let Some(u) = run::other_game_running().filter(|u| u.starts_with(&format!("play-{id}-"))) {
        return Err(format!("{u} is running"));
    }
    let none = "this build has no recommendations of its own (LarpCity has them since v1.3.1)";
    if !layers::larp_like(id) {
        return Err(none.into());
    }
    ctx.ask = Some(if apply { vec!["recommend".to_string(), "--apply".to_string()] } else { vec!["recommend".to_string()] });
    let mut st = layers::plan(&ctx, id)?.pop().ok_or("nothing to start")?;
    (st.headless, st.null_sound, st.defaults, st.marker, st.watch) = (true, true, None, None, None);
    let logs = ctx.root.join("data").join("logs");
    std::fs::create_dir_all(&logs).map_err(|e| e.to_string())?;
    // Linux: the build's own words are in its data folder's logs (the start's batch file sends them there)
    let asked = ctx.data(run::shared_data(id).unwrap_or(id)).join("logs").join(format!("ask-{id}.log"));
    let _ = std::fs::remove_file(&asked);
    let log = logs.join(format!("recommend-{id}.log"));
    let mut started = run::start(&ctx, id, &st, &log)?;
    let t0 = std::time::Instant::now();
    while started.child.try_wait().map_err(|e| e.to_string())?.is_none() {
        if t0.elapsed() > Duration::from_secs(180) {
            run::stop(&mut started);
            let _ = started.child.wait();
            return Err("no answer in three minutes".into());
        }
        std::thread::sleep(Duration::from_millis(300));
    }
    let read = |f: &Path| std::fs::read(f).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default();
    recommend_text(&read(&asked)).or_else(|| recommend_text(&read(&log))).ok_or_else(|| none.to_string())
}

/// larp's answer out of everything a start under Proton prints: from its line "this PC" on, without the lines of
/// Wine and of the log (which have a time or a channel in front).
fn recommend_text(log: &str) -> Option<String> {
    let lines: Vec<&str> = log.lines().map(|l| l.trim_end()).skip_while(|l| !l.starts_with("this PC")).collect();
    let noise = |l: &str| l.contains("fixme:") || l.contains("err:") || l.contains("warn:") || l.starts_with("wine") || l.starts_with("20") && l.contains("Z ") || l.starts_with("[larp exited") || l.starts_with("Nothing was changed.");
    let kept: Vec<&str> = lines.into_iter().filter(|l| !noise(l)).collect();
    (!kept.is_empty()).then(|| kept.join("\n").trim_end().to_string())
}

/// `PlayVice --test <layer> <seconds>`: a start without a window (gamescope's headless screen, at most 30 frames a
/// second, or PLAY_TEST_RATE), the game stopped after the given seconds; prints what each step did.
fn test_run(id: &str, secs: u64) -> Result<(), String> {
    windowless(id, secs, false).map(|_| ())
}

/// What a measurement presses on the controller (larp's own scripted input): A every five seconds until the save
/// the game's first menu offers has had time to load, then nothing, so that the same scene stands still.
fn measure_script() -> String {
    let mut out = String::from("# PlayVice's measurement: into the save, then stand still\n");
    for t in (20..=90).step_by(5) {
        out.push_str(&format!("{t}s press A\n"));
    }
    out
}

/// `PlayVice --measure <card> <seconds>`: a start without a window that loads the save, stands still and stops:
/// the same scene every time, with frame generation off and the frame cap at 60, so that two cards or two
/// settings can be compared. Gives what it came to (kept in data/measure.txt), read from the layer's own log.
fn measure_run(id: &str, secs: u64) -> Result<perf::Measured, String> {
    let began = std::time::SystemTime::now();
    let (root, folder, label) = windowless(id, secs, true)?;
    // this start's logs: read, and out of the way of "the last session", which is for what was played
    let mut found = None;
    for log in perf::logs(&root, &folder, &[id]).into_iter().filter(|l| {
        l.metadata()
            .and_then(|m| m.modified())
            .is_ok_and(|t| t >= began)
    }) {
        let name = log
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let kept = log.with_file_name(if let Some(rest) = name.strip_prefix("play-") {
            format!("measure-{rest}")
        } else {
            format!("measure-{name}")
        });
        let log = if std::fs::rename(&log, &kept).is_ok() {
            kept
        } else {
            log
        };
        if found.is_none() {
            // (without the first half minute in the world, in which it is still coming in)
            found = perf::session_after(&log, 6).map(|s| (s, perf::card_use(&log)));
        }
    }
    let (s, (card, mem_mb)) = found.ok_or(format!("the game did not get into its world in {secs} seconds: no save that its first menu offers, or its pipelines were still being made"))?;
    let m = perf::Measured {
        when: began
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0),
        id: id.to_string(),
        label,
        median: s.median,
        low: s.low,
        high: s.high,
        slow: s.slow,
        samples: s.samples,
        card,
        mem_mb,
    };
    perf::keep(&root, &m);
    Ok(m)
}

/// A start without a window; the root, the card's data folder and its label. `measure`: for a measurement.
fn windowless(id: &str, secs: u64, measure: bool) -> Result<(PathBuf, String, String), String> {
    if let Some(u) = run::other_game_running() {
        return Err(format!("{u} is running"));
    }
    let app = App::new();
    let game_dir = game_folder(Path::new(app.game_text.trim())).ok_or("no game folder set (data/play.cfg game_dir=...)")?;
    let ctx = app.ctx(game_dir);
    if layers::larp_like(id) && !installs::is(id) {
        mods::ready(ctx.os, &ctx.root, id, run::shared_data(id).unwrap_or(id)).unwrap_or_else(|e| println!("mods: {e}"));
    }
    let steps = layers::plan(&ctx, id)?;
    std::fs::create_dir_all(ctx.root.join("data").join("logs")).map_err(|e| e.to_string())?;
    let count = steps.len();
    let folder = run::shared_data(id).unwrap_or(id).to_string();
    let label = steps.last().map(|s| s.label.clone()).unwrap_or_default();
    for (n, mut st) in steps.into_iter().enumerate() {
        if let Some((file, value)) = &st.marker {
            if std::fs::read_to_string(file).ok().as_deref() == Some(value.as_str()) {
                println!("{}: done before, skipped", st.label);
                continue;
            }
        }
        st.headless = true;
        st.null_sound = n + 1 == count;
        if measure && n + 1 == count {
            let script = ctx.data(&folder).join("measure-input.txt");
            std::fs::write(&script, measure_script())
                .map_err(|e| format!("{}: {e}", script.display()))?;
            let script = ctx.win(&script);
            // (the variables win over the settings file, which is not written)
            for pre in ["LARP", "LEILA"] {
                st.env.extend([
                    (format!("{pre}_INPUT_SCRIPT"), script.clone()),
                    (format!("{pre}_FRAME_GENERATION"), "off".into()),
                    (format!("{pre}_FRAME_RATE"), "60".into()),
                    (format!("{pre}_NO_MODS"), "1".into()),
                ]);
            }
        }
        // PLAY_TEST_SCRIPT: larp's scripted controller input for the game itself (a file inside the card's data
        // folder, which the sandbox shows the game), so that a start nobody plays can load a save
        if n + 1 == count {
            if let Some(script) = std::env::var_os("PLAY_TEST_SCRIPT")
                .map(PathBuf::from)
                .filter(|f| f.is_file())
            {
                let script = ctx.win(&script);
                st.env.extend([
                    ("LARP_INPUT_SCRIPT".into(), script.clone()),
                    ("LEILA_INPUT_SCRIPT".into(), script),
                ]);
            }
        }
        // PLAY_TEST_ENV="NAME=value NAME=value": variables for the game itself (the sandbox passes on none of this
        // program's own), to try a switch of the layer
        if n + 1 == count {
            st.env.extend(std::env::var("PLAY_TEST_ENV").unwrap_or_default().split_whitespace().filter_map(|w| w.split_once('=')).map(|(k, v)| (k.to_string(), v.to_string())));
        }
        // PLAY_TEST_RATE: another limit than 30 a second; 0 for none (a measurement of what a build can do)
        let rate = std::env::var("PLAY_TEST_RATE")
            .ok()
            .filter(|r| r.parse::<u32>().is_ok())
            .unwrap_or_else(|| if measure { "0" } else { "30" }.into());
        if rate != "0" {
            st.env.extend([
                ("VKD3D_FRAME_RATE".into(), rate.clone()),
                ("DXVK_FRAME_RATE".into(), rate),
            ]);
        }
        let limit = Duration::from_secs(if n + 1 == count { secs } else { 3600 });
        let log = run::log_path(&ctx.root, id);
        let t0 = std::time::Instant::now();
        let mut started = run::start(&ctx, id, &st, &log)?;
        let code = loop {
            if let Some(status) = started.child.try_wait().map_err(|e| e.to_string())? {
                break Some(started.code(status));
            }
            if t0.elapsed() >= limit {
                run::stop(&mut started);
                let _ = started.child.wait();
                break None;
            }
            std::thread::sleep(Duration::from_millis(500));
        };
        let t = t0.elapsed().as_secs();
        match code {
            Some(c) => println!("{}: ended with {c:?} after {t} s; log {}", st.label, log.display()),
            None => println!("{}: still running after {t} s, stopped; log {}", st.label, log.display()),
        }
        if let (Some(Some(0)), Some((file, value))) = (code, &st.marker) {
            let _ = std::fs::write(file, value);
        }
        // sleep a moment so the next step's log gets its own name
        std::thread::sleep(Duration::from_secs(1));
    }
    Ok((ctx.root.clone(), folder, label))
}

fn main() -> eframe::Result {
    let args: Vec<String> = std::env::args().collect();
    // `PlayVice --icon <file.png>`: the window's icon as a picture, for a desktop shortcut
    if args.len() == 3 && args[1] == "--icon" {
        if let Err(e) = std::fs::write(&args[2], theme::icon_png(256)) {
            eprintln!("{e}");
        }
        return Ok(());
    }
    if (args.len() == 3 || args.len() == 4) && args[1] == "--measure" {
        match measure_run(
            &args[2],
            args.get(3).and_then(|s| s.parse().ok()).unwrap_or(200),
        ) {
            Ok(m) => println!("{}", m.text()),
            Err(e) => {
                eprintln!("{e}");
                std::process::exit(1);
            }
        }
        return Ok(());
    }
    if (args.len() == 3 || args.len() == 4 && args[3] == "--apply") && args[1] == "--recommend" {
        let app = App::new();
        let done = game_folder(Path::new(app.game_text.trim())).ok_or_else(|| "no game folder set (data/play.cfg game_dir=...)".to_string()).and_then(|dir| recommend_run(app.ctx(dir), &args[2], args.len() == 4));
        match done {
            Ok(text) => println!("{text}"),
            Err(e) => {
                eprintln!("{e}");
                std::process::exit(1);
            }
        }
        return Ok(());
    }
    // `PlayVice --log`: the text of COPY LOG, for a PC where the window does not come up
    if args.len() == 2 && args[1] == "--log" {
        println!("{}", App::new().help_text("asked from the command line"));
        return Ok(());
    }
    if args.len() == 4 && args[1] == "--test" {
        if let Err(e) = test_run(&args[2], args[3].parse().unwrap_or(180)) {
            eprintln!("{e}");
        }
        return Ok(());
    }
    if args.len() == 3 && args[1] == "--build" {
        if let Err(e) = build_now(&args[2]) {
            eprintln!("{e}");
            std::process::exit(1);
        }
        return Ok(());
    }
    // `PlayVice --touchpad <unit>`: the touchpad key by hand, for a game that is already running in that systemd
    // scope (`play-cnf-rc-s-1234`); ends with it
    #[cfg(target_os = "linux")]
    if args.len() == 3 && args[1] == "--touchpad" {
        let unit = format!("{}.scope", args[2].trim_end_matches(".scope"));
        let asked = std::cell::Cell::new(std::time::Instant::now());
        let gone = || {
            if asked.get().elapsed() < Duration::from_secs(5) {
                return false;
            }
            asked.set(std::time::Instant::now());
            !std::process::Command::new("systemctl").args(["--user", "is-active", "--quiet", &unit]).status().is_ok_and(|s| s.success())
        };
        if let Err(e) = touchpad::run(gone) {
            eprintln!("{e}");
            std::process::exit(1);
        }
        return Ok(());
    }
    // `PlayVice --releases`: the start's look at larp's releases, by itself and with its outcome said
    if args.len() == 2 && args[1] == "--releases" {
        let (root, os, card) = (root(), system::os(), system::gpu().vendor);
        let flavor = larp::Flavor::of(os, card);
        match larp::check(flavor, &larp::load(&root, flavor)) {
            Ok(found) => {
                let new = larp::remember(&root, flavor, &found);
                println!("{} release tags of this PC's build at {} and {} ({}).", found.len(), larp::REPOS[0], larp::REPOS[1], if new { "some of them new here" } else { "none new here" });
                println!("PlayVice has cards up to LarpCity {}.", larp::base(os, &root).text());
                for r in releases_shown(&root, os, card) {
                    println!("card: LarpCity {} ({}, commit {}), folder {}", r.version.text(), r.tag, r.commit, r.version.folder());
                }
            }
            Err(e) => eprintln!("{e}"),
        }
        for fork in leila::LINES {
            let name = fork.name;
            match fork.check() {
                Ok(found) => {
                    let new = fork.remember(&root, &found);
                    println!(
                        "{} release tags at {} ({}).",
                        found.len(),
                        fork.repo,
                        if new {
                            "some of them new here"
                        } else {
                            "none new here"
                        }
                    );
                    match fork.newest(&root) {
                        Some(r) => println!(
                            "{name}'s card follows {name} {} ({}, commit {}); built here: {}.",
                            r.version.text(),
                            r.tag,
                            r.commit,
                            if fork.due(&root, &r) {
                                "not yet"
                            } else {
                                "yes, or tried"
                            }
                        ),
                        None => println!(
                            "{name}'s card is at {name} {}: nothing newer.",
                            fork.base.text()
                        ),
                    }
                }
                Err(e) => eprintln!("{e}"),
            }
        }
        return Ok(());
    }
    // `PlayVice --update`: the start's look at the update address, by itself and with its outcome said
    if args.len() == 2 && args[1] == "--update" {
        let cfg = Config::load(&root());
        let exe = std::env::current_exe().ok().and_then(|p| p.canonicalize().ok()).map(|p| system::plain(&p));
        match (exe, update::source(cfg.get("update"))) {
            (Some(exe), Some(from)) => {
                update::clean(&exe);
                match update::run(&from, &exe, &root().join("data").join("update")) {
                    Ok(Some(v)) => println!("PlayVice {v} is installed in the place of {} (from {from}).", update::VERSION),
                    Ok(None) => println!("PlayVice {} is the newest at {from}.", update::VERSION),
                    Err(e) => eprintln!("No update: {e}"),
                }
            }
            _ => eprintln!("No update address: update= in data/play.cfg, or PLAY_UPDATE_URL when PlayVice is built."),
        }
        return Ok(());
    }
    if args.len() == 3 && args[1] == "--print" {
        if let Err(e) = print_plan(&args[2]) {
            eprintln!("{e}");
        }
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
                eprintln!("PlayVice is running already{}", if playing { ": its window is closed while the game runs, and opens when the game ends." } else { ": its window was asked to the front." });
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
    if let Some((shared, exe)) = AWAY.get() {
        if shared.lock().unwrap().closed {
            while shared.lock().unwrap().busy {
                std::thread::sleep(Duration::from_millis(300));
            }
            let said = shared.lock().unwrap().status.clone();
            if let Some(exe) = exe {
                single::leave();
                let _ = std::process::Command::new(exe).env("PLAY_SAID", said).spawn();
            }
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_recommendation_is_larp_s_own_words_without_the_rest_of_the_log() {
        let log = "0024:fixme:ntdll:x stub\nthis PC        A card, 8 GB\nclass          Rtx40, Gb8\n0130:fixme:d3d:y stub\n\nRecommended (now -> recommended):\n  texture_detail : default -> 1 level down\n\nNothing was changed. `larp recommend --apply` writes these lines.\n[larp exited with code 0]\n";
        assert_eq!(recommend_text(log).as_deref(), Some("this PC        A card, 8 GB\nclass          Rtx40, Gb8\n\nRecommended (now -> recommended):\n  texture_detail : default -> 1 level down"));
        // a build without the command: its complaint is not an answer
        assert_eq!(recommend_text("error: unrecognized subcommand 'recommend'\n[larp exited with code 2]\n"), None);
    }
}
