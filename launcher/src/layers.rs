//! The layers in the package and how each one is started stock: what its own launcher or script does, for this
//! system and this card. Package layout (beside the PlayVice program):
//!   layers/<layer>/...   the programs (read only)
//!   nvidia/              NVIDIA's eight Streamline and DLSS DLLs (for NVIDIA RTX cards)
//!   data/<layer>/        what a layer writes: saves, caches, its Proton prefix (Linux) or its AppData (Windows)
//!   data/logs/           one log per start

use crate::system::{Gpu, Os, Proton, Vendor};
use std::path::{Path, PathBuf};

pub const GAME_EXE: &str = "game_scarlett_master.exe";

#[derive(Clone)]
pub struct Layer {
    pub id: &'static str,
    pub label: &'static str,
    pub note: &'static str,
    /// The file in layers/ that has to be there.
    pub file: &'static str,
    pub linux: bool,
    pub windows: bool,
    pub made_for: Option<Vendor>,
}

pub const LAYERS: &[Layer] = &[
    // Vodka Continued (git.gtahub.st/ClemEsBot1/vodka-continued): Vodka, a fork of larp, kept going by others after its
    // maker stopped. The program its makers publish, downloaded and checked on a first Play (the part cnf-vodkac of
    // build-all) and started as a LarpCity card is, with a data folder of its own. What the cards of the forks say is
    // written for this PC by leila.rs (the version they are at).
    Layer {
        id: "cnf-vodkac-s",
        label: "Vodka Continued 1.1.5, Series S",
        note: "Vodka, kept going by the community",
        file: "cnf-vodkac/bin/vodka-continued.exe",
        linux: true,
        windows: true,
        made_for: None,
    },
    Layer {
        id: "cnf-vodkac-x",
        label: "Vodka Continued 1.1.5, Series X",
        note: "Vodka, kept going by the community",
        file: "cnf-vodkac/bin/vodka-continued.exe",
        linux: true,
        windows: true,
        made_for: None,
    },
    // VIctory Suspect (github.com/DKSus17/Suspect): its engine Suspect Classic, a fork of larp for NVIDIA cards, the same
    // way (the part cnf-suspect).
    Layer {
        id: "cnf-suspect-s",
        label: "VIctory Suspect 3.3.1, Series S",
        note: "its engine Suspect Classic, for NVIDIA cards",
        file: "cnf-suspect/bin/suspect-classic.exe",
        linux: true,
        windows: true,
        made_for: Some(Vendor::Nvidia),
    },
    Layer {
        id: "cnf-suspect-x",
        label: "VIctory Suspect 3.3.1, Series X",
        note: "its engine Suspect Classic, for NVIDIA cards",
        file: "cnf-suspect/bin/suspect-classic.exe",
        linux: true,
        windows: true,
        made_for: Some(Vendor::Nvidia),
    },
    // PengVIn (rad:z2K8fticzSEZb5PF9YDFk2GHY3V3b): a Linux program of its own for AMD cards, with its own window for
    // settings, drivers and saves. Built from its source (the part pengvin of build-all.sh).
    Layer {
        id: "pengvin",
        label: "PengVIn 0.3.3",
        note: "a Linux program of its own for AMD cards, built from its source on a first Play; it opens its own window",
        file: "pengvin/bin/pengvin",
        linux: true,
        windows: false,
        made_for: Some(Vendor::Amd),
    },
    // WingVIn (git.gtahub.st/wingvindev/WingVIn): PengVIn for Windows, by makers of its own. Its program keeps its
    // settings, saves and shaders beside it, so it lives in data/wingvin/app; layers/wingvin has its build record.
    Layer {
        id: "wingvin",
        label: "WingVIn 0.1.22",
        note: "PengVIn for Windows, for Radeon RX 6000, 7000 and 9000; it opens its own window and updates itself",
        file: "wingvin/BUILD.txt",
        linux: false,
        windows: true,
        made_for: Some(Vendor::Amd),
    },
    // larp's release candidate for Linux as its makers released it (the Linux/Proton package): a folder, caches, a log and
    // saves of its own (data/cnf-rc), which start as a copy of v1.3.0's where there are any. Only in a package
    // that has layers/cnf-rc.
    Layer {
        id: "cnf-rc-s",
        label: "LarpCity 1.3.1 RC4, Series S",
        note: "larp v1.3.1-linux-rc.4, LarpCity's build for Linux, as released; starts with a copy of your 1.3.0 saves and caches",
        file: "cnf-rc/bin/larp-linux.exe",
        linux: true,
        windows: false,
        made_for: None,
    },
    Layer {
        id: "cnf-rc-x",
        label: "LarpCity 1.3.1 RC4, Series X",
        note: "larp v1.3.1-linux-rc.4, LarpCity's build for Linux, as released; starts with a copy of your 1.3.0 saves and caches",
        file: "cnf-rc/bin/larp-linux.exe",
        linux: true,
        windows: false,
        made_for: None,
    },
    // larp's release candidate v1.3.1-rc.4 for Windows (layers/cnf-131), built from larp's source on a first Play
    // (the part cnf-131 of build-all.ps1): the program for the card, and a data folder of its own (data/cnf-131)
    // that starts as a copy of the 1.3.0 card's saves and settings. Windows only: on Linux the release candidate is
    // the downloaded card above.
    Layer {
        id: "cnf-131-s",
        label: "LarpCity 1.3.1 RC4, Series S",
        note: "release candidate: larp v1.3.1-rc.4, built from its source on a first Play; its own caches, log and saves; for 6 to 12 GB cards",
        file: "cnf-131/bin/larp.exe",
        linux: false,
        windows: true,
        made_for: None,
    },
    Layer {
        id: "cnf-131-x",
        label: "LarpCity 1.3.1 RC4, Series X",
        note: "release candidate: larp v1.3.1-rc.4, built from its source on a first Play; its own caches, log and saves; for 16 GB cards and more",
        file: "cnf-131/bin/larp.exe",
        linux: false,
        windows: true,
        made_for: None,
    },
    // Leila 2.1.0 (github.com/tshadofr/Leila): its engine, which is larp's Windows line at the commit Leila names
    // with Leila's patches, built from source on a first Play (the part leila of build-all) and started as a
    // LarpCity card is, without Leila's launcher. On Windows a Leila that is installed already is used where it
    // stands. What the cards say is written for this PC by leila.rs (the version they are at).
    Layer {
        id: "leila-s",
        label: "Leila 2.1.0, Series S",
        note: "larp with Leila's patches, built from its source on a first Play; its own caches, log and saves; follows Leila's releases; for 6 to 12 GB cards",
        file: "leila/bin/leila.exe",
        linux: true,
        windows: true,
        made_for: None,
    },
    // Vodka, which Vodka Continued goes on from: its makers stopped and its source is gone, so nothing can build it any
    // more. Its cards show only where it is built already (`all`).
    Layer {
        id: "cnf-vodka-s",
        label: "Vodka 0.6.3, Series S",
        note: "Vodka v0.6.3, a fork of larp for NVIDIA cards, built from its source on a first Play; its own caches, log and saves; for 6 to 12 GB cards",
        file: "cnf-vodka/bin/streamline/sl.interposer.dll",
        linux: true,
        windows: true,
        made_for: Some(Vendor::Nvidia),
    },
    Layer {
        id: "cnf-vodka-x",
        label: "Vodka 0.6.3, Series X",
        note: "Vodka v0.6.3, a fork of larp for NVIDIA cards, built from its source on a first Play; its own caches, log and saves; for 16 GB cards and more",
        file: "cnf-vodka/bin/streamline/sl.interposer.dll",
        linux: true,
        windows: true,
        made_for: Some(Vendor::Nvidia),
    },
    Layer {
        id: "leila-x",
        label: "Leila 2.1.0, Series X",
        note: "larp with Leila's patches, built from its source on a first Play; its own caches, log and saves; follows Leila's releases; for 16 GB cards and more",
        file: "leila/bin/leila.exe",
        linux: true,
        windows: true,
        made_for: None,
    },
];

/// The commit a layer was built from, as its build record says (`commit:` in BUILD.txt, written by build-all).
pub fn built_commit(dir: &Path) -> Option<String> {
    let record = std::fs::read_to_string(dir.join("BUILD.txt")).ok()?;
    record.lines().find_map(|l| l.strip_prefix("commit:")).map(|c| c.trim().to_string()).filter(|c| !c.is_empty())
}

/// A card whose engine is larp (LarpCity's, or Leila's, which is larp renamed): it keeps larp's settings file and saves,
/// and PlayVice sets that file. Not Leila with its own launcher: there that launcher's choices decide a start.
pub fn larp_like(id: &str) -> bool {
    id.starts_with("cnf-") || id.starts_with("leila-") || id.starts_with("own-larp-")
}

impl Layer {
    /// The file in layers/ that says the layer is there, on this system and for this card. LarpCity has three
    /// programs, each built from its own source: on Windows one for AMD cards and one for NVIDIA's and the rest.
    pub fn file_on(&self, os: Os, card: Vendor) -> &'static str {
        match (self.id, os) {
            ("cnf-131-s" | "cnf-131-x", Os::Windows) if card == Vendor::Amd => "cnf-131/bin/larp-amd.exe",
            _ => self.file,
        }
    }
}

/// forks.txt as it was when this program was built: shown when the repository is not on this PC.
const FORKS_LIST: &str = include_str!("../forks.txt");

/// A fork from forks.txt or data/own-forks.txt: built from its source the first time it is played, and started the
/// way its build record (layers/<id>/BUILD.txt, written by build-fork.sh or build-fork.ps1) says.
#[derive(Clone, Debug)]
pub struct Fork {
    pub id: String,
    pub name: String,
    pub address: String,
    pub commit: String,
    pub note: String,
    /// From data/own-forks.txt: added by the user.
    pub own: bool,
}

fn leak(s: String) -> &'static str {
    Box::leak(s.into_boxed_str())
}

fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 40
        && !id.starts_with('-')
        && id != "list"
        && id.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

/// A note's first sentence, short enough for a card.
fn short(note: &str) -> String {
    let first = note.split(". ").next().unwrap_or("").trim_end_matches('.');
    if first.chars().count() <= 88 { first.to_string() } else { first.chars().take(85).collect::<String>() + "..." }
}

/// The lines of a fork list: id | name | card | address | commit | program | note
fn parse_forks(text: &str, own: bool, into: &mut Vec<(Layer, Fork)>) {
    for line in text.lines() {
        if line.trim_start().starts_with('#') {
            continue;
        }
        let f: Vec<&str> = line.splitn(7, '|').map(str::trim).collect();
        if f.len() < 4
            || !valid_id(f[0])
            || f[3].is_empty()
            || LAYERS.iter().any(|l| l.id == f[0])
            || into.iter().any(|(l, _)| l.id == f[0])
        {
            continue;
        }
        let (card, system) = f[2].split_once('/').unwrap_or((f[2], ""));
        let made_for = match card {
            "nvidia" => Some(Vendor::Nvidia),
            "amd" => Some(Vendor::Amd),
            _ => None,
        };
        let name = if f[1].is_empty() { f[0] } else { f[1] };
        let note = f.get(6).copied().unwrap_or("");
        let layer = Layer {
            id: leak(f[0].to_string()),
            label: leak(name.to_string()),
            note: leak(short(note)),
            file: leak(format!("{}/BUILD.txt", f[0])),
            linux: true,
            windows: system != "linux",
            made_for,
        };
        let fork = Fork {
            id: f[0].to_string(),
            name: name.to_string(),
            address: f[3].to_string(),
            commit: f.get(4).copied().unwrap_or("").to_string(),
            note: note.to_string(),
            own,
        };
        into.push((layer, fork));
    }
}

pub fn own_list(root: &Path) -> PathBuf {
    root.join("data").join("own-forks.txt")
}

/// The folder a player picked for downloads, as the build scripts get it: a folder play-build in it (the scripts put
/// several folders of their own there), or the folder itself when it is one already.
pub fn work_in(picked: &Path) -> PathBuf {
    if picked.file_name().is_some_and(|n| n.eq_ignore_ascii_case("play-build")) {
        picked.to_path_buf()
    } else {
        picked.join("play-build")
    }
}

/// PLAY_WORK, when the environment names where the build scripts work.
pub fn work_named() -> Option<PathBuf> {
    std::env::var_os("PLAY_WORK").filter(|w| !w.is_empty()).map(PathBuf::from)
}

/// The build scripts' own place for sources, downloads and build output when nothing names another: play-build in
/// the user's cache folder (%LOCALAPPDATA% on Windows), which is on the system drive.
pub fn work_usual() -> Option<PathBuf> {
    if cfg!(windows) {
        return Some(PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("play-build"));
    }
    let cache = std::env::var_os("XDG_CACHE_HOME").filter(|v| !v.is_empty()).map(PathBuf::from);
    Some(cache.or_else(|| Some(PathBuf::from(std::env::var_os("HOME")?).join(".cache")))?.join("play-build"))
}

/// Where a build PlayVice starts works when the player chose no folder: never on another drive than PlayVice's own
/// folder. The usual place when that is on PlayVice's drive, else a folder play-build in PlayVice's folder: a
/// player who put PlayVice on a second drive gets nothing compiled on the system drive.
pub fn work_for(root: &Path, usual: Option<PathBuf>, same_drive: &dyn Fn(&Path, &Path) -> bool) -> PathBuf {
    match usual {
        Some(usual) if same_drive(root, &usual) => usual,
        _ => root.join("play-build"),
    }
}

/// The folder of a card of a larp release found after this PlayVice was made (cnf-1-3-2-s: cnf-1-3-2).
fn run_folder(id: &str) -> Option<&str> {
    id.strip_prefix("cnf-")
        .filter(|rest| rest.starts_with(|c: char| c.is_ascii_digit()) && rest.contains('-'))
        .and(id.strip_suffix("-s").or_else(|| id.strip_suffix("-x")))
}

/// The old Vodka: its source is gone, so what is here is all there is.
pub fn gone(id: &str) -> bool {
    matches!(id, "cnf-vodka-s" | "cnf-vodka-x")
}

/// PengVIn and WingVIn: programs with a window of their own, for AMD cards only.
pub fn apart(id: &str) -> bool {
    matches!(id, "pengvin" | "wingvin")
}

/// A card whose program its makers publish ready-made: PlayVice downloads and checks it, and needs no Git, Rust or
/// compiler for that.
pub fn ready(id: &str) -> bool {
    id == "wingvin" || crate::leila::line(id).is_some_and(|l| l.ready)
}

/// Why this PC cannot play a card at all; None when it can be tried.
pub fn refused(id: &str, card: Vendor) -> Option<String> {
    let name = if id == "pengvin" { "PengVIn" } else { "WingVIn" };
    (apart(id) && card != Vendor::Amd).then(|| {
        format!("{name} is for AMD Radeon cards (RX 6000, 7000 and 9000) and does not run on this one, say its makers. Vodka Continued does.")
    })
}

/// What an uninstall of the card `id` deletes: its program in layers/ and what its build left behind (its source
/// and build output in the scripts' work folder), so that the next Play builds it from nothing. Saves, settings and
/// caches (data/) are not among them. Nothing for a card no script can build again (a release candidate that came
/// as a download), and nothing for a name that is not a card's.
pub fn uninstall_targets(root: &Path, work: Option<&Path>, id: &str) -> Vec<PathBuf> {
    // (nothing can build the old Vodka again either)
    if !valid_id(id) || id.starts_with("cnf-rc") || gone(id) {
        return Vec::new();
    }
    let mut v = Vec::new();
    match LAYERS.iter().find(|l| l.id == id) {
        Some(l) => {
            let folder = l.file.split('/').next().unwrap_or(id);
            v.push(root.join("layers").join(folder));
            // build-all's sources: one folder for each of the card's builds (cnf-131-amd, cnf-131-nvidia)
            if let Some(src) = work.map(|w| w.join("src")) {
                let mut found: Vec<PathBuf> = std::fs::read_dir(&src).into_iter().flatten().flatten().map(|e| e.path()).collect();
                found.retain(|p| {
                    p.is_dir()
                        && p.file_name()
                            .and_then(|n| n.to_str())
                            .is_some_and(|n| n == folder || n.strip_prefix(folder).is_some_and(|r| r.starts_with('-')))
                });
                found.sort();
                v.extend(found);
            }
        }
        // a release of larp found after this PlayVice was made: its folder, and the source build-all keeps for
        // the part larp-release
        None if run_folder(id).is_some() => {
            v.push(root.join("layers").join(run_folder(id).unwrap_or(id)));
            v.extend(work.map(|w| w.join("src").join("larp-release")));
        }
        None => {
            v.push(root.join("layers").join(id));
            // build-fork's: FORKS_DIR, on Linux ~/Games/forks, on Windows the work folder's forks
            let forks = std::env::var_os("FORKS_DIR").filter(|f| !f.is_empty()).map(PathBuf::from).or_else(|| {
                if cfg!(windows) {
                    work.map(|w| w.join("forks"))
                } else {
                    std::env::var_os("HOME").map(|h| PathBuf::from(h).join("Games").join("forks"))
                }
            });
            v.extend(forks.map(|f| f.join(id)));
        }
    }
    v.retain(|p| p.is_dir());
    v
}

/// Deletes what [`uninstall_targets`] names; how many folders went.
pub fn uninstall(root: &Path, work: Option<&Path>, id: &str) -> Result<usize, String> {
    let targets = uninstall_targets(root, work, id);
    // what the player put beside the program comes back with the next build
    crate::mods::keep(root, crate::run::shared_data(id).unwrap_or(id))?;
    for t in &targets {
        // never a folder that is not a card's own: one named by the card, inside a folder made for cards
        if t.components().count() < 4 || t == root {
            return Err(format!("not a card's folder: {}", t.display()));
        }
        std::fs::remove_dir_all(t).map_err(|e| format!("{}: {e}", t.display()))?;
    }
    Ok(targets.len())
}

/// Everything PlayVice shows: the layers it always has, then the forks of forks.txt (the repository's own when it
/// is on this PC, else the copy inside the program), then the user's own (data/own-forks.txt).
pub fn all(root: &Path, source: Option<&Path>) -> (Vec<Layer>, Vec<Fork>) {
    let mut found = Vec::new();
    let list = source.and_then(|s| std::fs::read_to_string(s.join("launcher").join("forks.txt")).ok());
    parse_forks(list.as_deref().unwrap_or(FORKS_LIST), false, &mut found);
    if let Ok(own) = std::fs::read_to_string(own_list(root)) {
        parse_forks(&own, true, &mut found);
    }
    // a release candidate is a download: its cards are there only with its folder
    let mut layers: Vec<Layer> = LAYERS
        .iter()
        .filter(|l| !(l.id.starts_with("cnf-rc") || gone(l.id)) || root.join("layers").join(l.file).is_file())
        .cloned()
        .collect();
    let mut forks = Vec::new();
    for (l, f) in found {
        layers.push(l);
        forks.push(f);
    }
    (layers, forks)
}

fn bare(address: &str) -> &str {
    address.trim().trim_end_matches('/').trim_end_matches(".git")
}

/// A fork of one's own: its https address is written to data/own-forks.txt. Gives the fork's id (the one it has
/// already, when the address is in a list).
pub fn add_own(root: &Path, address: &str, layers: &[Layer], forks: &[Fork]) -> Result<String, String> {
    let addr = address.trim().trim_end_matches('/');
    let plain = addr.starts_with("https://")
        && addr.len() > 12
        && addr.chars().all(|c| c.is_ascii_alphanumeric() || "._~/:@%+-".contains(c));
    if !plain {
        return Err("Paste the fork's https address, like https://github.com/someone/their-fork".into());
    }
    if let Some(f) = forks.iter().find(|f| bare(&f.address).eq_ignore_ascii_case(bare(addr))) {
        return Ok(f.id.clone());
    }
    let slug = |s: &str| {
        s.to_ascii_lowercase()
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
            .collect::<String>()
            .trim_matches('-')
            .to_string()
    };
    let mut parts = bare(addr).rsplit('/');
    let repo = parts.next().unwrap_or("");
    let owner = parts.next().unwrap_or("");
    let taken = |id: &str| !valid_id(id) || layers.iter().any(|l| l.id == id);
    let mut id = slug(repo);
    if taken(&id) {
        id = format!("{}-{id}", slug(owner));
    }
    if taken(&id) {
        return Err(format!("No free name for {repo}: add it by hand to data/own-forks.txt"));
    }
    let file = own_list(root);
    let mut text = std::fs::read_to_string(&file).unwrap_or_default();
    if text.is_empty() {
        text.push_str("# Forks added by hand, as   id | name | card | address | commit | program | note   (see forks.txt)\n");
    }
    if !text.ends_with('\n') {
        text.push('\n');
    }
    text.push_str(&format!("{id} | {repo} | any | {addr} | | | own fork\n"));
    if let Some(d) = file.parent() {
        std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
    }
    std::fs::write(&file, text).map_err(|e| format!("{}: {e}", file.display()))?;
    Ok(id)
}

#[derive(Clone, Debug)]
pub enum Via {
    /// proton run <exe> (on Windows: the program itself)
    Proton,
    /// A script that does everything itself: a build, or a copy step
    Script,
    /// A program of this system with a window of its own (PengVIn, WingVIn)
    Native,
}

#[derive(Clone, Debug)]
pub struct Step {
    pub label: String,
    pub exe: PathBuf,
    pub args: Vec<String>,
    pub env: Vec<(String, String)>,
    pub cwd: PathBuf,
    /// No window and no sound (a preparation step)
    pub headless: bool,
    /// Skipped while this file holds this text; written after the step succeeds.
    pub marker: Option<(PathBuf, String)>,
    pub tries: u32,
    /// The start stops when this step fails.
    pub required: bool,
    pub via: Via,
    /// A sound device that plays nothing (Linux test starts: the game has sound, nobody hears it)
    pub null_sound: bool,
    /// Windows: in a console window of its own, where a script can ask (a build on a PC that lacks the build tools).
    pub window: bool,
    /// The game's step: the layer's settings file and PlayVice's own choices for options the player has not set
    /// (`key`, `value`). They are written into the file before the start, once (`write_defaults`).
    pub defaults: Option<(PathBuf, Vec<(String, String)>)>,
    /// The game's step: its program's file name, by which a start knows the game is still there (run.rs, `runs_in`).
    pub watch: Option<String>,
}

pub struct Ctx {
    pub os: Os,
    pub gpu: Gpu,
    pub root: PathBuf,
    pub game_dir: PathBuf,
    pub proton: Option<Proton>,
    pub sandbox: bool,
    pub gamescope: bool,
    /// cnf_stream_budget= in data/play.cfg: LarpCity's --stream-budget (megabytes). None: nothing is named and LarpCity takes its own
    pub cnf_stream_budget: Option<u32>,
    /// What the window's LARPCITY box chose (cnf.rs): the weak-card preset, the button icons, v1.3.0's option
    pub cnf: crate::cnf::Start,
    /// source= in data/play.cfg: the PlayVice repository on this PC, whose launcher/ scripts build what is not in the
    /// package yet
    pub source: Option<PathBuf>,
    /// The processors a game is held to (the window's THIS PC, by hand; see fit.rs). None: all of them.
    pub cpus: Option<Vec<usize>>,
    /// How many processor threads a game has: the PC's, or as many as `cpus` names.
    pub game_threads: usize,
    /// The compiler's parallel jobs in a build PlayVice starts. None: what the build script takes itself.
    pub build_jobs: Option<usize>,
    /// The installs the player already had (installs.rs): started where they stand.
    pub installs: Vec<crate::installs::Install>,
    /// work= in data/play.cfg: where the build scripts download sources and build (their PLAY_WORK). None: their
    /// own place (see work_dir).
    pub work: Option<PathBuf>,
    /// larp's releases after the ones PlayVice has cards for (larp.rs): each a card built from its source.
    pub releases: Vec<crate::larp::Release>,
    /// The newest release of each fork whose card follows its releases (leila.rs).
    pub newest: crate::leila::Newest,
    /// A question to a LarpCity build in the place of a start (main.rs, recommend_run): the words that take the
    /// place of `run <game> --execute`, the first before the game and the rest after it. None: a start.
    pub ask: Option<Vec<String>>,
    /// Every place on this PC where a build keeps saves and pipelines, and what a start does about a save that is
    /// further on another build (follow.rs).
    pub places: Vec<crate::follow::Place>,
    pub follow: crate::follow::Mode,
}

impl Ctx {
    /// The fork whose releases a card follows and the newest release known of it, when there is one after the
    /// release PlayVice builds by itself.
    pub fn follows(&self, id: &str) -> Option<(&'static crate::leila::Line, &crate::larp::Release)> {
        crate::leila::follows(&self.newest, id)
    }

    pub fn layers(&self) -> PathBuf {
        self.root.join("layers")
    }
    pub fn data(&self, id: &str) -> PathBuf {
        self.root.join("data").join(id)
    }
    pub fn nvidia(&self) -> PathBuf {
        self.root.join("nvidia")
    }
    pub fn game_exe(&self) -> PathBuf {
        self.game_dir.join(GAME_EXE)
    }
    /// A path as the Windows program sees it.
    pub fn win(&self, p: &Path) -> String {
        match self.os {
            Os::Windows => p.display().to_string(),
            Os::Linux => format!("Z:{}", p.display().to_string().replace('/', "\\")),
        }
    }
    pub fn linux(&self) -> bool {
        self.os == Os::Linux
    }
    fn nvidia_ready(&self) -> bool {
        self.gpu.vendor == Vendor::Nvidia
            && [
                "sl.interposer.dll",
                "sl.common.dll",
                "sl.dlss.dll",
                "sl.dlss_g.dll",
                "sl.reflex.dll",
                "sl.pcl.dll",
                "nvngx_dlss.dll",
                "nvngx_dlssg.dll",
            ]
            .iter()
            .all(|f| self.nvidia().join(f).is_file())
    }
}

fn kv(k: &str, v: impl Into<String>) -> (String, String) {
    (k.to_string(), v.into())
}

/// The keys LarpCity's own settings file holds a value for (its F10 menu writes data/<title>/settings.ini; `default`
/// is no value). larp lets an environment variable win over that file, so a default of ours for such a key would
/// undo what the player chose at every start.
fn cnf_saved(data: &Path) -> std::collections::HashSet<String> {
    let mut keys = std::collections::HashSet::new();
    let Ok(titles) = std::fs::read_dir(data) else { return keys };
    for title in titles.flatten() {
        let Ok(text) = std::fs::read_to_string(title.path().join("settings.ini")) else { continue };
        for line in text.lines() {
            let line = line.trim();
            if line.starts_with(';') || line.starts_with('[') {
                continue;
            }
            if let Some((key, value)) = line.split_once('=') {
                let value = value.trim();
                if !value.is_empty() && !value.eq_ignore_ascii_case("default") {
                    keys.insert(key.trim().to_string());
                }
            }
        }
    }
    keys
}

/// A card's first data folder as a copy of another card's saves and settings, without its crash records and
/// temporary files: written beside its place and moved in whole, so that a copy that stops halfway leaves nothing.
fn seed_data(from: &Path, card: &Path) -> std::io::Result<()> {
    fn copy(from: &Path, to: &Path) -> std::io::Result<()> {
        std::fs::create_dir_all(to)?;
        for e in std::fs::read_dir(from)? {
            let e = e?;
            let name = e.file_name();
            if matches!(name.to_str(), Some("stalls.log" | "crashes.log" | "temp")) {
                continue;
            }
            let (a, b) = (e.path(), to.join(&name));
            if a.is_dir() { copy(&a, &b)? } else { std::fs::copy(&a, &b).map(|_| ())? }
        }
        Ok(())
    }
    let part = card.join("data.part");
    let _ = std::fs::remove_dir_all(&part);
    copy(from, &part)?;
    std::fs::rename(&part, card.join("data"))
}

/// A word of a batch file's command line, in quotes where it needs them; None for one cmd.exe cannot be given safely.
fn batch_word(w: &str) -> Option<String> {
    if w.is_empty() || w.contains(['"', '%', '\r', '\n', '^', '!']) {
        return None;
    }
    Some(if w.contains([' ', '\t', '&', '(', ')', '<', '>', '|', ';', ',', '=']) { format!("\"{w}\"") } else { w.to_string() })
}

/// A program and its arguments as one line of a batch file.
fn batch_line(exe: &str, args: &[String]) -> Option<String> {
    let mut line = format!("\"{}\"", batch_word(exe)?.trim_matches('"'));
    for a in args {
        line.push(' ');
        line.push_str(&batch_word(a)?);
    }
    Some(line)
}

/// The batch file of a build in a window of its own: the script with the window's keyboard and screen (CON), and
/// the window kept open when it stops, so that what it said can be read.
fn setup_batch(exe: &str, args: &[String]) -> Option<String> {
    let line = batch_line(exe, args)?;
    Some(format!(
        "@echo off\r\ntitle PlayVice: building\r\n{line} <CON >CON 2>&1\r\nif errorlevel 1 goto failed\r\nexit /b 0\r\n:failed\r\necho. >CON\r\necho The build stopped. Do what it names above, then press Play in PlayVice again: it carries on where it was. >CON\r\npause <CON >CON\r\nexit /b 1\r\n"
    ))
}

/// A batch file for cmd.exe that starts `exe` with `args` and its output in `log`, then adds the exit code to the
/// log and passes it on (as larp's linux/run.sh does). None when a word cannot be written safely in a batch file.
fn cmd_batch(exe: &str, args: &[String], log: &str) -> Option<String> {
    let word = batch_word;
    let line = batch_line(exe, args)?;
    let log = format!("\"{}\"", word(log)?.trim_matches('"'));
    Some(format!(
        "@echo off\r\n{line} > {log} 2>&1\r\nset LARP_RC=%ERRORLEVEL%\r\necho [larp exited with code %LARP_RC%] >> {log}\r\nexit /b %LARP_RC%\r\n"
    ))
}

fn s(v: &[&str]) -> Vec<String> {
    v.iter().map(|x| x.to_string()).collect()
}

pub(crate) fn step(label: &str, exe: PathBuf, args: Vec<String>, env: Vec<(String, String)>, cwd: PathBuf) -> Step {
    Step {
        label: label.into(),
        exe,
        args,
        env,
        cwd,
        headless: false,
        marker: None,
        tries: 1,
        required: true,
        via: Via::Proton,
        null_sound: false,
        window: false,
        defaults: None,
        watch: None,
    }
}

/// The file beside a layer's settings file that names the options PlayVice gave its own choice for.
fn defaults_marker(ini: &Path) -> PathBuf {
    ini.with_file_name("playvice-defaults.txt")
}

/// The options PlayVice gave its choice for in this settings file before: not given again, so that `default` in
/// the layer's menu stays the player's choice.
fn defaults_given(ini: &Path) -> std::collections::HashSet<String> {
    std::fs::read_to_string(defaults_marker(ini))
        .unwrap_or_default()
        .lines()
        .map(|l| l.trim().to_string())
        .filter(|l| !l.is_empty())
        .collect()
}

/// PlayVice's own choices, written into the layer's settings file for options that are at `default` there: once
/// for each option. The layer's menu refuses to change an option an environment variable sets ("Fixed by ... in
/// the environment: not changed here"), so a choice of ours that came as a variable could never be changed in the
/// game. In the file it is the player's from then on. Gives the options that were written.
pub fn write_defaults(ini: &Path, defaults: &[(String, String)]) -> Vec<String> {
    let Some(mut file) = crate::larpini::File::load(ini) else { return Vec::new() };
    let mut given = defaults_given(ini);
    let mut written = Vec::new();
    for (key, value) in defaults {
        if given.contains(key) {
            continue;
        }
        // an option or a value this layer's version does not have is left out
        let fits = file.get(key).is_some_and(|o| o.takes(value));
        if file.chosen(key).is_none() && fits && file.set(key, value).is_ok() {
            written.push(key.clone());
        }
        given.insert(key.clone());
    }
    let mut keys: Vec<&String> = given.iter().collect();
    keys.sort();
    let _ = std::fs::write(defaults_marker(ini), keys.iter().map(|k| format!("{k}\n")).collect::<String>());
    written
}

/// The options PlayVice has a choice of its own for (`ours` in `plan`).
pub const OURS: [&str; 6] = ["frame_rate", "upscaler", "upscaler_mode", "reflex", "frame_generation", "frame_generator"];

/// Counts these options as given: PlayVice's choice for them is not written any more.
pub fn settle_defaults(ini: &Path, more: impl Iterator<Item = String>) -> Result<(), String> {
    let mut keys: Vec<String> = defaults_given(ini).into_iter().chain(more).collect();
    keys.sort();
    keys.dedup();
    let at = defaults_marker(ini);
    std::fs::write(&at, keys.iter().map(|k| format!("{k}\n")).collect::<String>()).map_err(|e| format!("{}: {e}", at.display()))
}

/// The step that builds a layer that is not in the package yet, from source, with the repository's own scripts:
/// build-all --only for the layers PlayVice always has, build-fork --install for the forks of the lists. Linux runs
/// the .sh scripts with bash, Windows the .ps1 scripts with Windows PowerShell (told not to ask anything: there is
/// nobody at a keyboard for it).
pub fn build_step(ctx: &Ctx, id: &str) -> Option<Step> {
    let shell = if ctx.linux() { crate::system::which("bash")? } else { crate::system::powershell()? };
    build_step_with(ctx, id, shell)
}

/// What Windows PowerShell is started with for a build script. A build that may ask (a tool is missing, and the
/// script offers to install it in a window of its own) is not told -NonInteractive: with it Read-Host fails
/// ("Windows PowerShell is in NonInteractive mode") and the build stops at its first question.
fn powershell_words(ask: bool) -> Vec<String> {
    let all = ["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-File"];
    all.iter().filter(|w| !(ask && **w == "-NonInteractive")).map(|w| w.to_string()).collect()
}

fn build_step_with(ctx: &Ctx, id: &str, shell: PathBuf) -> Option<Step> {
    let launcher = ctx.source.as_ref()?.join("launcher");
    let root = ctx.root.display().to_string();
    let builtin = LAYERS.iter().find(|l| l.id == id);
    if builtin.is_some_and(|l| if ctx.linux() { !l.linux } else { !l.windows }) {
        return None;
    }
    // no script builds a release candidate: it comes with its folder. Nor the old Vodka: its source is gone
    if id.starts_with("cnf-rc") || gone(id) {
        return None;
    }
    // build-all names a layer by its folder in layers/ (cnf-131-s and cnf-131-x: cnf-131). A release of larp found
    // after this PlayVice was made is its part larp-release, told which commit, folder and name
    let fresh = crate::larp::of(&ctx.releases, id);
    let part = if fresh.is_some() {
        Some("larp-release".to_string())
    } else {
        builtin.map(|l| l.file.split('/').next().unwrap_or(id).to_string())
    };
    let own = kv("OWN_LIST", own_list(&ctx.root).display().to_string());
    // Windows without Git, Rust or the C++ Build Tools (a PC that has PlayVice.exe and nothing else): the script
    // may ask to install them, in a window of its own
    // (Leila's own build script also needs Python)
    let leila = crate::leila::is(id);
    // (a program that is only downloaded needs none of them)
    let ask = !ctx.linux() && !ready(id) && (!crate::system::build_tools() || (leila && !crate::system::python()));
    let (script, before, args, mut env) = if ctx.linux() {
        let (script, args) = match part {
            Some(part) => ("build-all.sh", vec!["--only".to_string(), part, root]),
            None => ("build-fork.sh", vec!["--install".to_string(), root, id.to_string()]),
        };
        (script, vec![], args, vec![own, kv("NICE", "19")])
    } else {
        let (script, mut args) = match part {
            Some(part) => ("build-all.ps1", vec!["-Only".to_string(), part, "-NoAsk".to_string(), root]),
            None => ("build-fork.ps1", vec!["-Install".to_string(), root, "-NoAsk".to_string(), id.to_string()]),
        };
        if ask {
            args.retain(|a| a != "-NoAsk");
        }
        // LarpCity has a program for AMD cards and one for the rest: the script builds the one for this PC's card
        let card = kv("PLAY_CARD", if ctx.gpu.vendor == Vendor::Amd { "amd" } else { "nvidia" });
        (script, powershell_words(ask), args, vec![own, card])
    };
    let script = launcher.join(script);
    if !script.is_file() {
        return None;
    }
    if let Some(r) = fresh {
        env.extend([
            kv("PLAY_LARP_COMMIT", r.commit.as_str()),
            kv("PLAY_LARP_FOLDER", r.version.folder()),
            kv("PLAY_LARP_NAME", format!("LarpCity v{}", r.version.text())),
        ]);
    }
    // A fork's card is kept at its newest release: its part is told its commit, name and tag (without them it takes
    // the release sources.txt names, as it does for a ready-made program the player did not say yes to)
    if let Some((fork, r)) = ctx.follows(id).filter(|(fork, r)| fork.takes(&ctx.root, r)) {
        let up = fork.key.to_uppercase();
        env.extend([
            kv(&format!("PLAY_{up}_COMMIT"), r.commit.as_str()),
            kv(&format!("PLAY_{up}_NAME"), format!("{} {}", fork.name, r.version.text())),
            kv(&format!("PLAY_{up}_TAG"), fork.tag(r)),
        ]);
    }
    // Where the scripts download and build. On Windows also what Rust itself fetches and writes while it builds:
    // cargo's downloads of the packages a source needs (CARGO_HOME), the compiler a source asks for (RUSTUP_HOME;
    // rustup installs it there when it is missing) and the compiler's temporary files. Without these they go to the
    // user's folder on the system drive, whatever drive the player chose. rustup and cargo themselves are found
    // on PATH as before.
    if let Some(work) = &ctx.work {
        env.push(kv("PLAY_WORK", work.display().to_string()));
        if !ctx.linux() {
            env.push(kv("CARGO_HOME", work.join("cargo-home").display().to_string()));
            env.push(kv("RUSTUP_HOME", work.join("rustup-home").display().to_string()));
            let tmp = work.join("tmp");
            if std::fs::create_dir_all(&tmp).is_ok() {
                env.push(kv("TEMP", tmp.display().to_string()));
                env.push(kv("TMP", tmp.display().to_string()));
            }
        }
    }
    // the scripts of both systems take the number of parallel jobs from JOBS
    if let Some(jobs) = ctx.build_jobs {
        env.push(kv("JOBS", jobs.to_string()));
    }
    let mut args_all = before;
    args_all.push(script.display().to_string());
    args_all.extend(args);
    let mut st = if ask {
        let file = ctx.root.join("data").join("logs").join(format!("setup-{id}.cmd"));
        std::fs::create_dir_all(file.parent()?).ok()?;
        std::fs::write(&file, setup_batch(&shell.display().to_string(), &args_all)?).ok()?;
        let cmd = std::env::var_os("ComSpec").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("cmd.exe"));
        step("build", cmd, vec!["/c".to_string(), file.display().to_string()], env, launcher)
    } else {
        step("build", shell, args_all, env, launcher)
    };
    st.window = ask;
    st.via = Via::Script;
    Some(st)
}

/// The steps of a start. Files the start needs (folders, the batch file that keeps a log) are made here.
pub fn plan(ctx: &Ctx, id: &str) -> Result<Vec<Step>, String> {
    // An install the player already had: its own folders, where they stand. Nothing of it is made or copied here.
    let own = crate::installs::of(&ctx.installs, id).filter(|a| a.kind == crate::installs::Kind::Larp);
    // Leila that is installed already (Windows): Leila's cards keep their pipelines, saves and settings in it
    let home = if crate::leila::is(id) { crate::leila::home(&ctx.installs) } else { None };
    if crate::installs::is(id) {
        let a = own.ok_or("that install is not in PlayVice's list any more: add its folder again in the Library")?;
        if !a.exe().is_file() && !a.root.join("bin").join("larp-amd.exe").is_file() {
            return Err(format!("{} is not there any more. Was the install moved or removed?", a.exe().display()));
        }
        if ctx.linux() {
            return Err("An install of your own is started on Windows only.".into());
        }
    }
    // A release of larp found after this PlayVice was made: a LarpCity card like the others, in a folder named
    // after its number, that starts as a copy of the newest older card's saves and settings.
    let fresh = crate::larp::of(&ctx.releases, id);
    let fresh_folder = fresh.map(|r| r.version.folder());
    let layers = ctx.layers();
    let data = ctx.data(id);
    if own.is_none() {
        std::fs::create_dir_all(&data).map_err(|e| format!("{}: {e}", data.display()))?;
    }
    if let Some(why) = refused(id, ctx.gpu.vendor) {
        return Err(why);
    }
    if apart(id) {
        return apart_plan(ctx, id, &data);
    }
    let game = ctx.win(&ctx.game_exe());
    if !(own.is_some() || fresh.is_some() || is_larp_card(id)) {
        return fork_plan(ctx, id, &data, game);
    }
    // cnf-rc-*: larp's release candidate for Linux as downloaded (layers/cnf-rc), with everything it writes in
    // data/cnf-rc (Linux only).
    // Started as larp's own start does it: on Windows bin\launch.ps1 (series-s.cmd / series-x.cmd with
    // options.ini as shipped), on Linux linux/run.sh. Its build for the system and card: the Linux/Proton build,
    // the AMD build (AMD cards on Windows) or the Windows NVIDIA build.
    // leila-*: Leila's engine (layers/leila), which is larp renamed: the same start, its variables named
    // LEILA_... where larp's are LARP_..., with everything it writes in data/leila. On Windows with a Leila
    // that is installed already: that install's cache and data instead, and its engine until layers/leila is
    // built. Leila's launcher is not started; what it would choose is set in the game's own menu.
    // cnf-131-*: larp's release candidate for Windows built from its source (layers/cnf-131), with everything it
    // writes in data/cnf-131 (Windows only).
    // cnf-vodkac-*, cnf-suspect-*: Vodka Continued and Suspect Classic, forks of larp, as their makers publish them
    // (layers/<folder>): the same start, Suspect's variables named SUSPECT_..., with everything they write in
    // data/<folder>. cnf-vodka-*: the Vodka before it. They start empty; a save comes over as for any build
    // (follow.rs).
    // own-larp-*: LarpCity as its makers pack it, in a folder of the player's (Windows only): its own bin, and
    // its own cache and data beside bin, as its 3-Play-...bat files set them. Nothing is copied into it and
    // none of our defaults are passed: it starts with what it has.
    let v131 = id.starts_with("cnf-131");
    let leila = id.starts_with("leila");
    let fork = if own.is_none() && fresh.is_none() { crate::leila::of(id) } else { None };
    let kind = Kind::of(id);
    let series_s = id.ends_with("-s");
    let folder = if let Some(f) = &fresh_folder {
        f.as_str()
    } else if let Some(l) = fork {
        l.folder
    } else if v131 {
        "cnf-131"
    } else {
        "cnf-rc"
    };
    let pre = kind.pre();
    let leila_bin = if leila { crate::leila::bin(&ctx.root, &ctx.installs) } else { None };
    let bin = own.map(|a| a.root.join("bin")).or(leila_bin).unwrap_or_else(|| layers.join(folder).join("bin"));
    let shared = own.or(home).map(|a| a.root.clone()).unwrap_or_else(|| ctx.data(folder));
    // Where a release's saves and settings come from, once, with the Proton prefix that goes with them: the build
    // before it. A fork starts empty.
    let console_end = if series_s { "s" } else { "x" };
    let older: Vec<String> = if fresh.is_some() {
        // the releases found before this one, the newest first, then the cards PlayVice always has (1.3.0's folder
        // is what a PlayVice before 1.5.3 left)
        let mut found: Vec<&crate::larp::Release> =
            ctx.releases.iter().filter(|o| fresh.is_none_or(|r| o.version < r.version)).collect();
        found.sort_by(|a, b| b.version.cmp(&a.version));
        found
            .iter()
            .map(|o| o.version.folder())
            .chain([if ctx.linux() { "cnf-rc" } else { "cnf-131" }.to_string(), "cnf-130".to_string()])
            .collect()
    } else if fork.is_some() || own.is_some() {
        vec![]
    } else {
        vec!["cnf-130".to_string()]
    };
    let from: Vec<(PathBuf, PathBuf)> = older.iter().map(|l| (ctx.data(l), ctx.data(&format!("{l}-{console_end}")))).collect();
    let first = from.iter().map(|(d, _)| d).find(|d| d.join("data").is_dir());
    let exe = if let Some(l) = fork {
        bin.join(l.exe)
    } else if ctx.linux() {
        bin.join("larp-linux.exe")
    } else if ctx.gpu.vendor == Vendor::Amd && (own.is_none() || bin.join("larp-amd.exe").is_file()) {
        bin.join("larp-amd.exe")
    } else if let Some(a) = own {
        a.exe()
    } else {
        bin.join("larp.exe")
    };
    let mut env = vec![
        kv(&var(pre, "CACHE_DIR"), ctx.win(&shared.join("cache"))),
        kv(&var(pre, "DATA_DIR"), ctx.win(&shared.join("data"))),
    ];
    // Our defaults for what LarpCity's own menu (F10) also sets: passed only while its settings file has no value
    // for the key, because larp lets the environment win over the file.
    // (before the release candidate's first start: the settings it is about to get a copy of)
    let saved = match first {
        Some(from) if !shared.join("data").is_dir() => cnf_saved(&from.join("data")),
        _ => cnf_saved(&shared.join("data")),
    };
    // Windows: the release candidate's saves and settings come over here, once (Linux has a step for it below,
    // which copies the caches too). The 1.3.0 card's own are only read.
    if !ctx.linux()
        && !shared.join("data").exists()
        && let Some(from) = first
    {
        seed_data(&from.join("data"), &shared)
            .map_err(|e| format!("the saves of the 1.3.0 card could not be copied for this card: {e}"))?;
    }
    // They go into that file before the start (`write_defaults`), where the layer's menu can change them. As
    // variables only while there is no file yet (a build's very first start: larp writes it then), because
    // the menu refuses to change what a variable sets.
    let ini = shared.join("data").join(crate::saves::TITLE).join("settings.ini");
    let coming = !shared.join("data").is_dir()
        && first.is_some_and(|from| from.join("data").join(crate::saves::TITLE).join("settings.ini").is_file());
    let in_file = ini.is_file() || coming;
    let given = defaults_given(&ini);
    let mut defaults = Defaults { makers: ctx.cnf.makers, saved, given, in_file, queued: Vec::new() };
    if own.is_none() && home.is_none() {
        defaults.add(&mut env, "frame_rate", &var(pre, "FRAME_RATE"), "60");
    }
    // the switch AS ITS MAKERS SET IT: none of ours, and what the makers' launcher writes into the file
    if ctx.cnf.makers && in_file && defaults.given.is_empty() && own.is_none() && home.is_none() {
        defaults.queued.extend(crate::makers::first(id));
    }
    let mut args = vec!["run".to_string(), game, "--execute".into()];
    if series_s {
        args.extend(s(&["--console", "series-s"]));
    }
    if let Some(mb) = ctx.cnf_stream_budget {
        args.extend(["--stream-budget".to_string(), mb.to_string()]);
    }
    if ctx.linux() {
        linux_env(ctx, &bin, kind, &mut env, &mut defaults);
    } else {
        windows_env(ctx, &bin, own, home, kind, &mut env, &mut args);
    }
    let console = if series_s { "Series S" } else { "Series X" };
    let label = if let Some(r) = fresh {
        format!("LarpCity {} ({console})", r.version.text())
    } else if own.is_some() {
        format!("LarpCity, your install ({console})")
    } else if let Some(l) = fork {
        format!("{} {} ({console})", l.name, l.version(&ctx.root, ctx.follows(id).map(|(_, r)| r)))
    } else {
        format!("LarpCity 1.3.1 RC4 ({console})")
    };
    add_options(ctx, id, &bin, kind, &mut env);
    let mut steps = Vec::new();
    if ctx.linux() && !from.is_empty() {
        steps.push(seed_step(ctx, &shared, &data, &from));
    }
    let args = match ctx.ask.as_deref() {
        Some([word, rest @ ..]) => [word.clone(), args[1].clone()].into_iter().chain(rest.iter().cloned()).collect(),
        _ => args,
    };
    if ctx.linux() {
        // The release has no switch for a log file, and what a program prints is lost under Proton. As larp's
        // own linux/run.sh: a batch file starts it with its output in a file, one per start in
        // its data folder's logs/ (run.sh's Larp/logs/play.log), which its makers ask for in reports.
        let logs = shared.join("logs");
        std::fs::create_dir_all(&logs).map_err(|e| format!("{}: {e}", logs.display()))?;
        let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
        let log = ctx.win(&logs.join(if ctx.ask.is_some() { format!("ask-{id}.log") } else { format!("play-{id}-{secs}.log") }));
        if let Some(batch) = cmd_batch(&ctx.win(&exe), &args, &log) {
            // (a question has a file of its own: cmd.exe reads a start's file while its game runs)
            let file = logs.join(if ctx.ask.is_some() { format!("ask-{id}.cmd") } else { format!("start-{id}.cmd") });
            std::fs::write(&file, batch).map_err(|e| format!("{}: {e}", file.display()))?;
            // "cmd.exe" in full: Proton's own starter finds no program named "cmd" and ends without a word
            let mut game = step(&label, PathBuf::from("cmd.exe"), vec!["/c".into(), ctx.win(&file)], env, bin);
            game.defaults = Some((ini, defaults.queued));
            game.watch = exe.file_name().map(|n| n.to_string_lossy().into_owned());
            steps.push(game);
            return Ok(steps);
        }
    }
    // an install starts in its own folder, as its scripts start it
    let cwd = own.map(|a| a.root.clone()).unwrap_or(bin);
    let watch = exe.file_name().map(|n| n.to_string_lossy().into_owned());
    let mut game = step(&label, exe, args, env, cwd);
    game.defaults = Some((ini, defaults.queued));
    game.watch = watch;
    steps.push(game);
    Ok(steps)
}

/// The cards that are LarpCity or one of its forks as PlayVice knows them.
fn is_larp_card(id: &str) -> bool {
    matches!(id, "cnf-rc-s" | "cnf-rc-x" | "cnf-131-s" | "cnf-131-x") || crate::leila::of(id).is_some()
}

/// Whose engine a start is of: where its variables and words differ from larp's.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Larp,
    Leila,
    Vodka,
    VodkaC,
    Suspect,
}

impl Kind {
    fn of(id: &str) -> Kind {
        match crate::leila::of(id).map(|l| l.key) {
            Some("leila") => Kind::Leila,
            Some("vodka") => Kind::Vodka,
            Some("vodkac") => Kind::VodkaC,
            Some("suspect") => Kind::Suspect,
            _ => Kind::Larp,
        }
    }
    /// What its variables begin with.
    fn pre(self) -> &'static str {
        match self {
            Kind::Leila => "LEILA",
            Kind::Suspect => "SUSPECT",
            _ => "LARP",
        }
    }
    /// Vodka, before and after its makers changed.
    fn vodka(self) -> bool {
        matches!(self, Kind::Vodka | Kind::VodkaC)
    }
    /// The forks whose makers publish them ready-made. They size their own reading and memory from the PC.
    fn ready(self) -> bool {
        matches!(self, Kind::VodkaC | Kind::Suspect)
    }
}

/// A layer's own variable: LARP_... for larp and Vodka, LEILA_... for Leila, SUSPECT_... for Suspect.
fn var(pre: &str, name: &str) -> String {
    format!("{pre}_{name}")
}

/// PlayVice's choices for what the layer's own menu also sets.
struct Defaults {
    /// The switch AS ITS MAKERS SET IT: none of ours.
    makers: bool,
    /// Keys the settings file already has a value for, and keys PlayVice gave before.
    saved: std::collections::HashSet<String>,
    given: std::collections::HashSet<String>,
    /// There is a settings file to write into.
    in_file: bool,
    queued: Vec<(String, String)>,
}

impl Defaults {
    fn add(&mut self, env: &mut Vec<(String, String)>, key: &str, var: &str, value: &str) {
        if self.makers || self.saved.contains(key) || self.given.contains(key) {
            return;
        }
        if self.in_file {
            self.queued.push((key.to_string(), value.to_string()));
        } else {
            env.push(kv(var, value));
        }
    }
}

/// What a start under Proton adds.
fn linux_env(ctx: &Ctx, bin: &Path, kind: Kind, env: &mut Vec<(String, String)>, defaults: &mut Defaults) {
    // as LarpCity's run.sh, from the threads the game has
    let (cpus, pre) = (ctx.game_threads, kind.pre());
    env.extend([kv("VKD3D_CONFIG", "pipeline_library_app_cache"), kv("VKD3D_DISABLE_EXTENSIONS", "")]);
    // (Suspect has its replacement shaders inside the program)
    if kind != Kind::Suspect {
        env.push(kv(&var(pre, "SHADER_REPLACE"), ctx.win(&bin.join("shader-replace"))));
    }
    if !kind.ready() {
        env.extend([
            // no LARP_PRELOAD_THREADS: since v1.1.8 run.sh leaves it to larp's own RAM-aware cap
            kv(&var(pre, "DSTORAGE_WORKERS"), (cpus * 2 / 3).clamp(4, 16).to_string()),
            kv(&var(pre, "DSTORAGE_STAGING_MB"), "128"),
            kv(&var(pre, "DSTORAGE_CACHE_GB"), "64"),
        ]);
    }
    // Vodka and Suspect do not look for AMD's files beside their program by themselves (their launchers name the folder)
    if (kind.vodka() || kind == Kind::Suspect) && bin.join("fsr").is_dir() {
        env.push(kv(&var(pre, "FSR_PATH"), ctx.win(&bin.join("fsr"))));
    }
    match ctx.gpu.vendor {
        Vendor::Nvidia => {
            env.extend([
                kv("PROTON_FORCE_NVAPI", "1"),
                kv("VKD3D_FILTER_DEVICE_NAME", "NVIDIA"),
                kv("DXVK_FILTER_DEVICE_NAME", "NVIDIA"),
            ]);
            // larp's "NVIDIA shader heap" (F10, Memory): its own `nv-profile --mb 2048` writes NVIDIA's
            // settings store on Windows, which Proton's NVAPI layer refuses, so the row fell back to 512 MiB
            // at every start. This makes that layer answer larp with 2048 MiB (setting 0x1ABC0F, in bytes).
            // It is what larp shows and warns about; the Linux driver itself has no such setting.
            env.push(kv("DXVK_NVAPI_DRS_SETTINGS", "0x1ABC0F=0x80000000"));
            let dlss = bin.join("dlss");
            if dlss.join("nvngx_dlss.dll").is_file() {
                env.push(kv(&var(pre, "DLSS_PATH"), ctx.win(&dlss)));
                defaults.add(env, "upscaler", &var(pre, "UPSCALER"), "dlss");
                // (Vodka's variable takes a number where larp's takes the mode's name: its own default stays)
                if !kind.vodka() {
                    defaults.add(env, "upscaler_mode", &var(pre, "UPSCALER_SCALE"), "balanced");
                }
                defaults.add(env, "reflex", &var(pre, "REFLEX"), "boost");
                // (Vodka's and Suspect's DLSS frame generation goes through Streamline, beside their program)
                if if kind.vodka() || kind == Kind::Suspect {
                    bin.join("streamline").join("sl.interposer.dll").is_file()
                } else {
                    dlss.join("nvngx_dlssg.dll").is_file()
                } {
                    defaults.add(env, "frame_generation", &var(pre, "FRAME_GENERATION"), "2x");
                    defaults.add(env, "frame_generator", &var(pre, "FRAME_GENERATOR"), "dlss");
                }
            }
        }
        // as larp's own linux/run.sh: RADV, and the breakable-glass prepass kept on it
        Vendor::Amd => {
            env.push(kv("AMD_VULKAN_ICD", "RADV"));
            if !kind.ready() {
                env.push(kv(&var(pre, "AMD_GLASS_PREPASS"), "1"));
            }
        }
        Vendor::Other => {}
    }
    // setup.sh puts Microsoft's d3dcompiler_47 into the prefix; here it is beside the program
    env.extend(d3dcompiler(ctx));
    // the button icons: larp's own pick, a moment after its start, can miss a controller that is plugged in
    if !ctx.cnf.prompts.is_empty() && ctx.cnf.prompts != "auto" {
        env.push(kv(&var(pre, "PROMPTS"), ctx.cnf.prompts.as_str()));
    }
    // larp's opt-in for Linux since v1.3.0 (cnf.rs), off unless chosen
    if ctx.cnf.heaps && !kind.ready() {
        env.push(kv(&crate::cnf::HEAPS.0.replacen("LARP", pre, 1), crate::cnf::HEAPS.1));
    }
}

/// What a start on Windows adds, to the environment and to the game's own arguments.
fn windows_env(
    ctx: &Ctx,
    bin: &Path,
    own: Option<&crate::installs::Install>,
    home: Option<&crate::installs::Install>,
    kind: Kind,
    env: &mut Vec<(String, String)>,
    args: &mut Vec<String>,
) {
    let (pre, leila) = (kind.pre(), kind == Kind::Leila);
    // since v1.2.0 each of LarpCity's builds has its own compiled replacement shaders, and larp reads every
    // file of the folder: bin\shader-replace, the one larp takes by itself, is the Linux build's
    let replace = bin.join(if ctx.gpu.vendor == Vendor::Amd { "shader-replace-amd" } else { "shader-replace-nvidia" });
    if replace.is_dir() {
        env.push(kv(&var(pre, "SHADER_REPLACE"), ctx.win(&replace)));
    }
    if leila {
        // As Leila's own package has them: AMD's files in amd beside the program, NVIDIA's (DLSS and the
        // Streamline kit) in the nvidia folder of its install, else in PlayVice's. And the game's folder,
        // which Leila's own start names too.
        let nvidia =
            home.map(|a| a.root.join("nvidia")).filter(|d| d.join("nvngx_dlss.dll").is_file()).unwrap_or_else(|| ctx.nvidia());
        if ctx.gpu.vendor == Vendor::Nvidia && nvidia.join("nvngx_dlss.dll").is_file() {
            env.push(kv(&var(pre, "DLSS_PATH"), ctx.win(&nvidia)));
        }
        env.push(kv(&var(pre, "FSR_PATH"), ctx.win(&bin.join(if bin.join("amd").is_dir() { "amd" } else { "fsr" }))));
        env.push(kv(&var(pre, "GAME_DIR"), ctx.win(&ctx.game_dir)));
    } else {
        env.extend([
            kv(&var(pre, "DLSS_PATH"), ctx.win(&bin.join("dlss"))),
            kv(&var(pre, "FSR_PATH"), ctx.win(&bin.join("fsr"))),
        ]);
    }
    if !kind.ready() {
        env.extend([
            kv(&var(pre, "DS_TRIGGERS"), "1"),
            kv(&var(pre, "PROMPTS"), if ctx.cnf.prompts.is_empty() { "auto" } else { ctx.cnf.prompts.as_str() }),
            kv(&var(pre, "TRAINER"), "1"),
        ]);
    } else if !ctx.cnf.prompts.is_empty() && ctx.cnf.prompts != "auto" {
        env.push(kv(&var(pre, "PROMPTS"), ctx.cnf.prompts.as_str()));
    }
    // the install's own key bindings, where its scripts keep them
    if let Some(controls) = own.map(|a| a.root.join("controls.ini")).filter(|c| c.is_file()) {
        env.push(kv(&var(pre, "CONTROLS_INI"), ctx.win(&controls)));
    }
    // (the forks' own starts give the game no words unless the player asked for them)
    if !leila && !kind.ready() {
        args.extend(s(&["--", "-skipToIIS"]));
    }
}

/// The frame counter, mods and the weak-card preset.
fn add_options(ctx: &Ctx, id: &str, bin: &Path, kind: Kind, env: &mut Vec<(String, String)>) {
    let pre = kind.pre();
    // the layer's own frame counter, from the start (F9 switches it in the game)
    if !ctx.cnf.panel.is_empty() {
        env.push(kv(&var(pre, "PERF_OVERLAY"), ctx.cnf.panel.as_str()));
    }
    // Mods: a variable for Vodka and Suspect, a link where the others look (mods.rs, `ready`); a build they are off for is
    // told to load none, whatever folder it would find them in.
    let mods = crate::mods::dir(&ctx.root);
    if ctx.cnf.mods_off.contains(crate::run::shared_data(id).unwrap_or(id)) {
        env.push(kv(&var(pre, "NO_MODS"), "1"));
    } else if (kind.vodka() || kind == Kind::Suspect) && crate::mods::any(&mods) {
        env.push(kv(&var(pre, "MODS_DIR"), ctx.win(&mods)));
    }
    // VISE comes in as the xinput1_4.dll beside the program, which Wine would pass over for its own
    if ctx.linux()
        && crate::mods::vise_on(bin)
        && let Some((_, v)) = env.iter_mut().find(|(k, _)| k == "WINEDLLOVERRIDES")
    {
        v.push_str(";xinput1_4=n,b");
    }
    // The weak-card preset (every LarpCity card, both systems): larp's own performance preset as two variables,
    // which win over the player's settings file while they are set and change nothing in it.
    if ctx.cnf.weak {
        for (name, value) in crate::cnf::WEAK {
            let name = name.replacen("LARP", pre, 1);
            env.retain(|(k, _)| *k != name);
            env.push(kv(&name, value));
        }
    }
}

/// Once: the release candidate's saves and settings start as a copy of v1.3.0's (those are only read), without their
/// crash records, so its reports hold its own crashes only; with them a copy of the shader caches and of the Proton
/// prefix's driver cache, so that what it can reuse is not compiled again.
fn seed_step(ctx: &Ctx, shared: &Path, data: &Path, from: &[(PathBuf, PathBuf)]) -> Step {
    let mut seed_args = vec![
        "-c".to_string(),
        SEED_SCRIPT.into(),
        "seed".into(),
        shared.display().to_string(),
        data.display().to_string(),
        "1".to_string(),
    ];
    seed_args.extend(from.iter().flat_map(|(d, p)| [d.display().to_string(), p.display().to_string()]));
    let what = "Your saves, settings and shader caches copied for this card (once)";
    let mut seed = step(what, PathBuf::from("/bin/sh"), seed_args, vec![], ctx.root.clone());
    seed.via = Via::Script;
    seed.marker = Some((data.join("seeded.txt"), "1".into()));
    seed
}

const SEED_SCRIPT: &str = r#"set -eu
dst=${1:?}; ddst=${2:?}; caches=${3:?}; shift 3
[ -e "$dst/data" ] && exit 0
while [ $# -ge 2 ]; do
    src=$1; dsrc=$2; shift 2
    [ -d "$src/data" ] || continue
    mkdir -p "$dst"
    rm -rf -- "${dst:?}/data.part"
    cp -a --reflink=auto "$src/data" "$dst/data.part"
    rm -f -- "$dst/data.part/stalls.log" "$dst"/data.part/*/crashes.log
    rm -rf -- "$dst"/data.part/*/temp
    if [ "$caches" = 1 ]; then
        if [ -d "$src/cache" ] && [ ! -e "$dst/cache" ]; then
            rm -rf -- "${dst:?}/cache.part"
            cp -a --reflink=auto "$src/cache" "$dst/cache.part"
            mv "$dst/cache.part" "$dst/cache"
        fi
        if [ -d "$dsrc/shadercache" ] && [ -z "$(ls -A "$ddst/shadercache/nvidia" 2>/dev/null)" ]; then
            mkdir -p "$ddst/shadercache"
            cp -a --reflink=auto "$dsrc/shadercache/." "$ddst/shadercache/"
        fi
    fi
    mv "$dst/data.part" "$dst/data"
    exit 0
done"#;

/// Microsoft's D3DCompiler beside the program over Wine's own, which cannot compile VIctory's helper shaders.
/// Windows has Microsoft's itself.
fn d3dcompiler(ctx: &Ctx) -> Vec<(String, String)> {
    if ctx.linux() { vec![kv("WINEDLLOVERRIDES", "d3dcompiler_47=n,b")] } else { vec![] }
}

/// PengVIn and WingVIn: their own window is opened, with everything they write in data/<card>. PlayVice names the game
/// folder in their settings file when there is none yet; the rest is set in that window.
fn apart_plan(ctx: &Ctx, id: &str, data: &Path) -> Result<Vec<Step>, String> {
    let fail = |p: &Path, e: std::io::Error| format!("{}: {e}", p.display());
    let (label, exe, settings, env) = if id == "wingvin" {
        let app = data.join("app");
        // (without this word it starts itself a second time and the first ends at once: the game would count as over)
        let env = vec![kv("PENGVIN_NO_CONSOLE", "1")];
        ("WingVIn", app.join("WingVIn.exe"), app.join("config.toml"), env)
    } else {
        let mut env = Vec::new();
        for (name, folder) in
            [("XDG_CONFIG_HOME", "config"), ("XDG_DATA_HOME", "share"), ("XDG_STATE_HOME", "state"), ("XDG_CACHE_HOME", "cache")]
        {
            let dir = data.join(folder);
            std::fs::create_dir_all(&dir).map_err(|e| fail(&dir, e))?;
            env.push(kv(name, dir.display().to_string()));
        }
        let exe = ctx.layers().join("pengvin").join("bin").join("pengvin");
        ("PengVIn", exe, data.join("config").join("PengVIn").join("config.toml"), env)
    };
    if !exe.is_file() {
        return Err(format!("{} is not there. Uninstall the card in the Library and press Play again.", exe.display()));
    }
    let now = std::fs::read_to_string(&settings).unwrap_or_default();
    if let Some(text) = name_game(&now, &ctx.game_dir.display().to_string()) {
        let dir = settings.parent().unwrap_or(data);
        std::fs::create_dir_all(dir).map_err(|e| fail(dir, e))?;
        std::fs::write(&settings, text).map_err(|e| fail(&settings, e))?;
    }
    let mut st = step(label, exe.clone(), s(&["gui"]), env, exe.parent().unwrap_or(data).to_path_buf());
    st.via = Via::Native;
    Ok(vec![st])
}

/// PengVIn's settings file with the game's folder in it; None when it names one already.
fn name_game(text: &str, folder: &str) -> Option<String> {
    let top = text.lines().take_while(|l| !l.trim_start().starts_with('['));
    if top.into_iter().any(|l| l.split_once('=').is_some_and(|(k, _)| k.trim() == "game")) {
        return None;
    }
    let quoted = folder.replace('\\', "\\\\").replace('"', "\\\"");
    Some(format!("game = \"{quoted}\"\n{text}"))
}

/// A fork built by build-fork.sh: its build record says which program it is and how it starts. Its own "play" when it
/// has one (it sets everything itself), else "run <game> --execute".
fn fork_plan(ctx: &Ctx, id: &str, data: &Path, game: String) -> Result<Vec<Step>, String> {
    let dir = ctx.layers().join(id);
    let record = std::fs::read_to_string(dir.join("BUILD.txt")).map_err(|_| format!("{id} is not built yet"))?;
    let field = |k: &str| {
        record.lines().find_map(|l| l.strip_prefix(k)?.strip_prefix(':')).map(|v| v.trim().to_string()).filter(|v| !v.is_empty())
    };
    let exe = field("exe")
        .filter(|e| e.ends_with(".exe") && !e.contains(['/', '\\']))
        .ok_or(format!("{}: no program named", dir.join("BUILD.txt").display()))?;
    let prefix = field("prefix")
        .filter(|p| p.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit()))
        .unwrap_or_else(|| "VICTORY".into());
    let label = field("fork").unwrap_or_else(|| id.to_string());
    let mut env = vec![kv(&format!("{prefix}_DATA_DIR"), ctx.win(&data.join("data")))];
    if ctx.nvidia_ready() {
        env.push(kv(&format!("{prefix}_STREAMLINE_DIR"), ctx.win(&ctx.nvidia())));
    }
    env.extend(d3dcompiler(ctx));
    let args = if field("start").as_deref() == Some("play") {
        vec!["play".into(), game]
    } else {
        vec!["run".into(), game, "--execute".into()]
    };
    Ok(vec![step(&label, dir.join(exe), args, env, dir)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn our_choices_go_into_the_settings_file_where_the_menu_can_change_them() {
        let root = std::env::temp_dir().join(format!("playvice-defaults-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let mut c = ctx(Os::Linux);
        c.root = root.clone();
        c.game_dir = root.join("game");
        for d in ["layers/cnf-1-3-1/bin/dlss", "data/cnf-1-3-1/data/7952987A"] {
            std::fs::create_dir_all(root.join(d)).unwrap();
        }
        for f in ["nvngx_dlss.dll", "nvngx_dlssg.dll"] {
            std::fs::write(root.join("layers/cnf-1-3-1/bin/dlss").join(f), "x").unwrap();
        }
        let get = |st: &Step, k: &str| st.env.iter().filter(|(a, _)| a == k).map(|(_, v)| v.clone()).collect::<Vec<_>>();
        // no settings file yet (a build's very first start): our choices as variables, which the menu cannot change
        let steps = plan(&c, "cnf-1-3-1-s").unwrap();
        let game = steps.last().unwrap();
        assert_eq!(
            (get(game, "LARP_FRAME_RATE"), get(game, "LARP_FRAME_GENERATION"), get(game, "LARP_UPSCALER")),
            (vec!["60".to_string()], vec!["2x".to_string()], vec!["dlss".to_string()])
        );
        assert!(game.defaults.as_ref().unwrap().1.is_empty());
        // larp has written its file: our choices go into it and not into the environment; the player's own stay
        let ini = root.join("data/cnf-1-3-1/data/7952987A/settings.ini");
        let option = |name: &str, values: &str, key: &str, value: &str| {
            format!("; {name}. What it does.\n; Values: {values}. Takes effect at once.\n{key} = {value}\n\n")
        };
        let text = format!(
            "[picture]\n\n{}{}{}{}",
            option("Frame-rate cap", "default, 30, 40, 60", "frame_rate", "default"),
            option("Upscaler", "default, off, dlss, fsr", "upscaler", "fsr"),
            option("Frame generation", "default, off, 2x", "frame_generation", "default"),
            option("Frame generator", "default, fsr", "frame_generator", "default"),
        );
        std::fs::write(&ini, &text).unwrap();
        let steps = plan(&c, "cnf-1-3-1-s").unwrap();
        let game = steps.last().unwrap();
        for var in [
            "LARP_FRAME_RATE",
            "LARP_UPSCALER",
            "LARP_UPSCALER_SCALE",
            "LARP_REFLEX",
            "LARP_FRAME_GENERATION",
            "LARP_FRAME_GENERATOR",
        ] {
            assert!(get(game, var).is_empty(), "{var}");
        }
        let (file, defaults) = game.defaults.clone().unwrap();
        assert_eq!(file, ini);
        assert_eq!(
            defaults.iter().map(|(k, _)| k.as_str()).collect::<Vec<_>>(),
            ["frame_rate", "upscaler_mode", "reflex", "frame_generation", "frame_generator"]
        );
        // written: what the file has at default; not an option it lacks, nor a value it does not list
        assert_eq!(write_defaults(&file, &defaults), ["frame_rate", "frame_generation"]);
        let now = std::fs::read_to_string(&ini).unwrap();
        assert!(
            now.contains("frame_rate = 60")
                && now.contains("frame_generation = 2x")
                && now.contains("upscaler = fsr")
                && now.contains("frame_generator = default"),
            "{now}"
        );
        assert!(!now.contains("reflex") && !now.contains("upscaler_mode"));
        // once: `default` chosen in the menu afterwards stays the player's choice, in the file and in the environment
        std::fs::write(&ini, now.replace("frame_generation = 2x", "frame_generation = default")).unwrap();
        let steps = plan(&c, "cnf-1-3-1-s").unwrap();
        let game = steps.last().unwrap();
        assert!(get(game, "LARP_FRAME_GENERATION").is_empty() && game.defaults.as_ref().unwrap().1.is_empty());
        assert!(write_defaults(&ini, &defaults).is_empty());
        assert!(std::fs::read_to_string(&ini).unwrap().contains("frame_generation = default"));
        // AS ITS MAKERS SET IT: none of ours, in the file or as a variable, on a build that has none yet
        std::fs::remove_file(defaults_marker(&ini)).unwrap();
        std::fs::write(&ini, &text).unwrap();
        c.cnf.makers = true;
        for there in [true, false] {
            if !there {
                std::fs::remove_file(&ini).unwrap();
            }
            let steps = plan(&c, "cnf-1-3-1-s").unwrap();
            let game = steps.last().unwrap();
            assert!(game.defaults.as_ref().unwrap().1.is_empty());
            for var in [
                "LARP_FRAME_RATE",
                "LARP_UPSCALER",
                "LARP_UPSCALER_SCALE",
                "LARP_REFLEX",
                "LARP_FRAME_GENERATION",
                "LARP_FRAME_GENERATOR",
            ] {
                assert!(get(game, var).is_empty(), "{var}");
            }
        }
        // no file: nothing is made
        assert!(write_defaults(&root.join("none.ini"), &defaults).is_empty() && !root.join("none.ini").exists());
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_release_found_later_is_a_larpcity_card_built_by_the_part_larp_release() {
        use crate::larp::{Release, Version};
        let dir = std::env::temp_dir().join(format!("playvice-release-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let release = |rc: u32, commit: &str| Release {
            tag: format!("v1.3.2-rc.{rc}"),
            commit: commit.repeat(40),
            version: Version::new(1, 3, 2, Some(rc)),
        };
        let mut c = ctx(Os::Windows);
        c.root = dir.clone();
        c.game_dir = PathBuf::from("G");
        c.releases = vec![release(2, "b"), release(1, "a")];
        // built by build-all's part larp-release, told the commit of this PC's build, the folder and the name
        for (os, shell) in [(Os::Windows, "powershell.exe"), (Os::Linux, "bash")] {
            c.os = os;
            let st = build_step_with(&c, "cnf-1-3-2-rc-2-x", shell.into()).unwrap();
            let value = |k: &str| st.env.iter().find(|(n, _)| n == k).map(|(_, v)| v.as_str());
            assert!(
                st.args.iter().any(|a| a == "larp-release") && st.args.iter().any(|a| a.contains("build-all")),
                "{:?}",
                st.args
            );
            assert_eq!(
                (value("PLAY_LARP_COMMIT"), value("PLAY_LARP_FOLDER"), value("PLAY_LARP_NAME")),
                (Some("b".repeat(40).as_str()), Some("cnf-1-3-2-rc-2"), Some("LarpCity v1.3.2 RC2"))
            );
        }
        // started as a LarpCity card, with its own folder; its saves begin as the newest older card's: here the
        // candidate before it
        c.os = Os::Windows;
        let older = c.data("cnf-1-3-2-rc-1").join("data").join("7952987A");
        std::fs::create_dir_all(older.join("saves").join("slot1")).unwrap();
        std::fs::write(older.join("saves").join("slot1").join("save.bin"), "rc1 save").unwrap();
        std::fs::create_dir_all(c.data("cnf-1-3-1").join("data").join("7952987A")).unwrap();
        let steps = plan(&c, "cnf-1-3-2-rc-2-s").unwrap();
        let st = steps.last().unwrap();
        assert_eq!(st.exe, dir.join("layers").join("cnf-1-3-2-rc-2").join("bin").join("larp.exe"));
        assert!(st.label.contains("1.3.2 RC2") && st.args.contains(&"series-s".to_string()));
        let shared = c.data("cnf-1-3-2-rc-2");
        assert_eq!(
            st.env.iter().find(|(k, _)| k == "LARP_DATA_DIR").map(|(_, v)| v.clone()),
            Some(shared.join("data").display().to_string())
        );
        assert_eq!(
            std::fs::read_to_string(shared.join("data").join("7952987A").join("saves").join("slot1").join("save.bin")).unwrap(),
            "rc1 save"
        );
        assert_eq!(crate::run::shared_data("cnf-1-3-2-rc-2-s"), Some("cnf-1-3-2-rc-2"));
        assert_eq!(crate::run::shared_data("cnf-1-3-1-x"), Some("cnf-1-3-1"));
        // Uninstall: its program and the source the part keeps; never its saves
        std::fs::create_dir_all(dir.join("layers").join("cnf-1-3-2-rc-2").join("bin")).unwrap();
        std::fs::create_dir_all(dir.join("work").join("src").join("larp-release")).unwrap();
        let gone = uninstall_targets(&dir, Some(&dir.join("work")), "cnf-1-3-2-rc-2-s");
        assert_eq!(gone, vec![dir.join("layers").join("cnf-1-3-2-rc-2"), dir.join("work").join("src").join("larp-release")]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_chosen_download_folder_reaches_the_build_scripts() {
        let mut c = ctx(Os::Linux);
        let work = |c: &Ctx| {
            build_step_with(c, "cnf-1-3-1-s", PathBuf::from("bash"))
                .unwrap()
                .env
                .into_iter()
                .find(|(k, _)| k == "PLAY_WORK")
                .map(|(_, v)| v)
        };
        // not chosen: the scripts take their own place
        assert_eq!(work(&c), None);
        c.work = Some(work_in(Path::new("/big/disk")));
        assert_eq!(work(&c).as_deref(), Some("/big/disk/play-build"));
        // Windows: what Rust fetches and writes while it builds goes there too; Linux leaves Rust's own places alone
        let rust = |c: &Ctx| {
            build_step_with(c, "cnf-1-3-1-s", PathBuf::from("x"))
                .unwrap()
                .env
                .into_iter()
                .filter(|(k, _)| k == "CARGO_HOME" || k == "RUSTUP_HOME")
                .count()
        };
        assert_eq!(rust(&c), 0);
        c.os = Os::Windows;
        assert_eq!(work(&c).as_deref(), Some("/big/disk/play-build"));
        assert_eq!(rust(&c), 2);
        // nothing chosen: the usual place when it is on PlayVice's drive, else beside PlayVice's own files
        let usual = Some(PathBuf::from("/c/cache/play-build"));
        assert_eq!(work_for(Path::new("/c/PlayVice"), usual.clone(), &|_, _| true), PathBuf::from("/c/cache/play-build"));
        assert_eq!(work_for(Path::new("/d/PlayVice"), usual, &|_, _| false), PathBuf::from("/d/PlayVice/play-build"));
        assert_eq!(work_for(Path::new("/d/PlayVice"), None, &|_, _| true), PathBuf::from("/d/PlayVice/play-build"));
        // a folder that is one already is taken as it is
        assert_eq!(work_in(Path::new("/big/Play-Build")), PathBuf::from("/big/Play-Build"));
    }

    #[test]
    fn an_install_of_the_players_own_starts_where_it_stands() {
        use crate::installs::{Install, Kind};
        let dir = std::env::temp_dir().join(format!("playvice-own-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let (pkg, larp, leila) = (dir.join("pkg"), dir.join("Larp"), dir.join("Leila"));
        for f in [larp.join("bin").join("larp.exe"), larp.join("controls.ini"), leila.join("engine").join("leila.exe")] {
            std::fs::create_dir_all(f.parent().unwrap()).unwrap();
            std::fs::write(f, "x").unwrap();
        }
        let mut c = ctx(Os::Windows);
        c.root = pkg.clone();
        c.game_dir = PathBuf::from("G");
        c.cnf.panel = "mini".into();
        c.installs = vec![
            Install { stem: "own-larp-1".into(), kind: Kind::Larp, root: larp.clone(), found: false },
            Install { stem: "own-leila-1".into(), kind: Kind::Leila, root: leila.clone(), found: true },
        ];
        let show = |p: PathBuf| p.display().to_string();
        let value = |st: &Step, k: &str| st.env.iter().find(|(n, _)| n == k).map(|(_, v)| v.clone());

        // LarpCity as its makers pack it: its own program, cache, data and key bindings, started in its folder
        let steps = plan(&c, "own-larp-1-s").unwrap();
        assert_eq!(steps.len(), 1);
        let st = &steps[0];
        assert_eq!((&st.exe, &st.cwd), (&larp.join("bin").join("larp.exe"), &larp));
        assert_eq!(
            st.args[..5],
            [
                "run".to_string(),
                show(PathBuf::from("G").join(GAME_EXE)),
                "--execute".into(),
                "--console".into(),
                "series-s".into()
            ]
        );
        assert_eq!(value(st, "LARP_CACHE_DIR"), Some(show(larp.join("cache"))));
        assert_eq!(value(st, "LARP_DATA_DIR"), Some(show(larp.join("data"))));
        assert_eq!(value(st, "LARP_CONTROLS_INI"), Some(show(larp.join("controls.ini"))));
        assert_eq!(value(st, "LARP_PERF_OVERLAY").as_deref(), Some("mini"));
        // none of our defaults: it starts with what it has
        assert_eq!(value(st, "LARP_FRAME_RATE"), None);
        assert!(!plan(&c, "own-larp-1-x").unwrap()[0].args.contains(&"series-s".to_string()));

        // Leila that is installed already: PlayVice starts its engine itself, as a LarpCity card, in its folder, with
        // its cache and data; its launcher's command (play ...) is not used
        for f in [leila.join("engine").join("amd").join("a.dll"), leila.join("nvidia").join("nvngx_dlss.dll")] {
            std::fs::create_dir_all(f.parent().unwrap()).unwrap();
            std::fs::write(f, "x").unwrap();
        }
        let steps = plan(&c, "leila-x").unwrap();
        assert_eq!(steps.len(), 1);
        let st = &steps[0];
        assert_eq!((&st.exe, &st.cwd), (&leila.join("engine").join("leila.exe"), &leila.join("engine")));
        assert_eq!(st.args, ["run".to_string(), show(PathBuf::from("G").join(GAME_EXE)), "--execute".into()]);
        assert_eq!(plan(&c, "leila-s").unwrap()[0].args[3..], ["--console".to_string(), "series-s".into()]);
        assert_eq!(st.label, "Leila 2.1.0 (Series X)");
        assert_eq!(value(st, "LEILA_CACHE_DIR"), Some(show(leila.join("cache"))));
        assert_eq!(value(st, "LEILA_DATA_DIR"), Some(show(leila.join("data"))));
        assert_eq!(value(st, "LEILA_FSR_PATH"), Some(show(leila.join("engine").join("amd"))));
        assert_eq!(value(st, "LEILA_DLSS_PATH"), Some(show(leila.join("nvidia"))));
        assert_eq!(value(st, "LEILA_GAME_DIR").as_deref(), Some("G"));
        assert_eq!(value(st, "LEILA_PERF_OVERLAY").as_deref(), Some("mini"));
        // none of our defaults there either, and nothing of larp's names
        assert_eq!(value(st, "LEILA_FRAME_RATE"), None);
        assert!(!st.env.iter().any(|(n, _)| n.starts_with("LARP_")), "{:?}", st.env);
        // once PlayVice has built the engine itself, that one starts, still with the install's cache and data
        let built = pkg.join("layers").join("leila").join("bin");
        std::fs::create_dir_all(built.join("amd")).unwrap();
        std::fs::write(built.join("leila.exe"), "x").unwrap();
        let st = &plan(&c, "leila-x").unwrap()[0];
        assert_eq!((&st.exe, &st.cwd), (&built.join("leila.exe"), &built));
        assert_eq!(value(st, "LEILA_CACHE_DIR"), Some(show(leila.join("cache"))));
        assert_eq!(value(st, "LEILA_FSR_PATH"), Some(show(built.join("amd"))));
        // without an install: PlayVice's own folder for it, and its own default for the frame cap
        let mut alone = ctx(Os::Windows);
        alone.root = pkg.clone();
        let st = &plan(&alone, "leila-x").unwrap()[0];
        assert_eq!(value(st, "LEILA_DATA_DIR"), Some(show(pkg.join("data").join("leila").join("data"))));
        assert_eq!(value(st, "LEILA_FRAME_RATE").as_deref(), Some("60"));
        assert_eq!(value(st, "LEILA_DLSS_PATH"), None);

        // nothing was made: not in the installs, and no data folder for them in the package
        assert!(!larp.join("cache").exists() && !larp.join("data").exists() && !leila.join("data").exists());
        assert!(!pkg.join("data").join("own-larp-1-s").exists());
        // an install that is gone, one out of the list, and Linux: each says so
        std::fs::remove_file(larp.join("bin").join("larp.exe")).unwrap();
        assert!(plan(&c, "own-larp-1-s").unwrap_err().contains("not there any more"));
        assert!(plan(&c, "own-larp-9-s").unwrap_err().contains("not in PlayVice's list"));
        std::fs::write(larp.join("bin").join("larp.exe"), "x").unwrap();
        c.os = Os::Linux;
        assert!(plan(&c, "own-larp-1-s").unwrap_err().contains("Windows only"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn ctx(os: Os) -> Ctx {
        // the repository this program is built from: its launcher/ has the scripts
        let source = Path::new(env!("CARGO_MANIFEST_DIR")).parent().map(Path::to_path_buf);
        Ctx {
            os,
            gpu: Gpu { vendor: Vendor::Nvidia, name: "RTX".into(), mem_mib: None },
            root: PathBuf::from("pkg"),
            game_dir: PathBuf::new(),
            proton: None,
            sandbox: false,
            gamescope: false,
            cnf_stream_budget: None,
            cnf: Default::default(),
            source,
            cpus: None,
            game_threads: 12,
            build_jobs: None,
            installs: Vec::new(),
            work: None,
            releases: vec![crate::larp::Release {
                tag: "v1.3.1".into(),
                commit: "a".repeat(40),
                version: crate::larp::Version::new(1, 3, 1, None),
            }],
            newest: Vec::new(),
            ask: None,
            places: Vec::new(),
            follow: crate::follow::Mode::Ask,
        }
    }

    fn tail(st: &Step, n: usize) -> Vec<&str> {
        st.args[st.args.len() - n..].iter().map(String::as_str).collect()
    }

    #[test]
    fn an_uninstall_takes_the_program_and_its_build_and_leaves_the_saves() {
        let root = std::env::temp_dir().join(format!("playvice-uninstall-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let (pkg, work) = (root.join("pkg"), root.join("work"));
        for d in [
            "pkg/layers/cnf-131/bin",
            "pkg/layers/cnf-rc/bin",
            "pkg/data/cnf-131/data",
            "work/src/cnf-131-amd/target",
            "work/src/cnf-131-nvidia",
            "work/src/cnf-1310-x",
            "work/src/cnf-linux",
            "work/dl",
        ] {
            std::fs::create_dir_all(root.join(d)).unwrap();
        }
        let t = uninstall_targets(&pkg, Some(&work), "cnf-131-x");
        assert_eq!(t, [pkg.join("layers/cnf-131"), work.join("src/cnf-131-amd"), work.join("src/cnf-131-nvidia")]);
        // a download no script builds again, and names that are no card's
        assert!(uninstall_targets(&pkg, Some(&work), "cnf-rc-s").is_empty());
        assert!(
            uninstall_targets(&pkg, Some(&work), "../data").is_empty() && uninstall_targets(&pkg, Some(&work), "").is_empty()
        );
        assert_eq!(uninstall(&pkg, Some(&work), "cnf-131-s").unwrap(), 3);
        assert!(!pkg.join("layers/cnf-131").exists() && !work.join("src/cnf-131-amd").exists());
        assert!(pkg.join("data/cnf-131/data").is_dir() && pkg.join("layers/cnf-rc").is_dir());
        assert!(work.join("src/cnf-1310-x").is_dir() && work.join("src/cnf-linux").is_dir() && work.join("dl").is_dir());
        // again: nothing left to take
        assert_eq!(uninstall(&pkg, Some(&work), "cnf-131-s").unwrap(), 0);
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn linux_builds_with_the_sh_scripts() {
        let c = ctx(Os::Linux);
        let st = build_step_with(&c, "cnf-1-3-1-s", "bash".into()).unwrap();
        assert!(st.args[0].ends_with("build-all.sh"));
        assert_eq!(tail(&st, 3), ["--only", "larp-release", "pkg"]);
        let st = build_step_with(&c, "longroad", "bash".into()).unwrap();
        assert!(st.args[0].ends_with("build-fork.sh"));
        assert_eq!(tail(&st, 3), ["--install", "pkg", "longroad"]);
        assert!(matches!(st.via, Via::Script));
    }

    #[test]
    fn windows_builds_with_the_ps1_scripts_and_asks_nothing() {
        let c = ctx(Os::Windows);
        let st = build_step_with(&c, "cnf-1-3-1-x", "powershell.exe".into()).unwrap();
        assert_eq!(&st.args[..5], ["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-File"]);
        // a build that may ask is started so that it can: nothing that forbids a question
        assert_eq!(powershell_words(true), ["-NoProfile", "-ExecutionPolicy", "Bypass", "-File"]);
        assert_eq!(powershell_words(false)[1], "-NonInteractive");
        assert!(st.args[5].ends_with("build-all.ps1"));
        assert_eq!(tail(&st, 4), ["-Only", "larp-release", "-NoAsk", "pkg"]);
        let st = build_step_with(&c, "longroad", "powershell.exe".into()).unwrap();
        assert!(st.args[5].ends_with("build-fork.ps1"));
        assert_eq!(tail(&st, 4), ["-Install", "pkg", "-NoAsk", "longroad"]);
        assert!(st.env.iter().any(|(k, _)| k == "OWN_LIST"));
        assert!(matches!(st.via, Via::Script));
    }

    #[test]
    fn a_build_gets_its_jobs_from_this_pc_box() {
        let mut c = ctx(Os::Linux);
        let jobs = |st: &Step| st.env.iter().find(|(k, _)| k == "JOBS").map(|(_, v)| v.clone());
        assert_eq!(jobs(&build_step_with(&c, "longroad", "bash".into()).unwrap()), None);
        c.build_jobs = Some(4);
        assert_eq!(jobs(&build_step_with(&c, "longroad", "bash".into()).unwrap()), Some("4".into()));
        assert_eq!(jobs(&build_step_with(&c, "cnf-1-3-1-x", "bash".into()).unwrap()), Some("4".into()));
        c.os = Os::Windows;
        assert_eq!(jobs(&build_step_with(&c, "cnf-1-3-1-s", "powershell.exe".into()).unwrap()), Some("4".into()));
    }

    #[test]
    fn a_layer_for_the_other_system_is_not_built() {
        // no script builds a release candidate, on either system; PengVIn is for Linux, WingVIn for Windows
        for os in [Os::Windows, Os::Linux] {
            assert!(build_step_with(&ctx(os), "cnf-rc-x", "bash".into()).is_none());
        }
        let part = |os, id: &str| build_step_with(&ctx(os), id, "x".into()).is_some();
        assert_eq!((part(Os::Linux, "pengvin"), part(Os::Windows, "pengvin")), (true, false));
        assert_eq!((part(Os::Linux, "wingvin"), part(Os::Windows, "wingvin")), (false, true));
        assert_eq!(
            tail(&build_step_with(&ctx(Os::Linux), "cnf-vodkac-s", "bash".into()).unwrap(), 3),
            ["--only", "cnf-vodkac", "pkg"]
        );
        assert_eq!(
            tail(&build_step_with(&ctx(Os::Windows), "cnf-suspect-x", "powershell.exe".into()).unwrap(), 4),
            ["-Only", "cnf-suspect", "-NoAsk", "pkg"]
        );
    }

    #[test]
    fn cnf_has_a_program_for_each_system_and_card() {
        let file = |id: &str, os, card| LAYERS.iter().find(|l| l.id == id).unwrap().file_on(os, card);
        assert_eq!(file("cnf-131-x", Os::Windows, Vendor::Other), "cnf-131/bin/larp.exe");
        assert_eq!(file("cnf-rc-s", Os::Linux, Vendor::Nvidia), "cnf-rc/bin/larp-linux.exe");
        assert_eq!(file("cnf-131-x", Os::Windows, Vendor::Nvidia), "cnf-131/bin/larp.exe");
        assert_eq!(file("cnf-131-x", Os::Windows, Vendor::Amd), "cnf-131/bin/larp-amd.exe");
    }

    #[test]
    fn the_cnf_box_reaches_the_start_and_only_where_it_belongs() {
        let root = std::env::temp_dir().join(format!("playvice-layers-test-{}", std::process::id()));
        let mut c = ctx(Os::Linux);
        c.root = root.clone();
        c.game_dir = root.join("game");
        for d in ["cnf-1-3-1/bin/shader-replace", "cnf-rc/bin/shader-replace"] {
            std::fs::create_dir_all(root.join("layers").join(d)).unwrap();
        }
        c.cnf = crate::cnf::Start {
            weak: true,
            prompts: "playstation".into(),
            heaps: true,
            touchpad: false,
            panel: "mini".into(),
            ..Default::default()
        };
        let get = |st: &Step, k: &str| st.env.iter().filter(|(a, _)| a == k).map(|(_, v)| v.clone()).collect::<Vec<_>>();
        let steps = plan(&c, "cnf-rc-x").unwrap();
        let game = steps.last().unwrap();
        assert!(game.args[1].ends_with("data\\cnf-rc\\logs\\start-cnf-rc-x.cmd"));
        // the weak-card preset: larp's two settings by name, once
        assert_eq!(get(game, "LARP_UPSCALER_SCALE"), ["ultra performance"]);
        assert_eq!(get(game, "LARP_TEXTURE_DETAIL"), ["2 levels down"]);
        // the button icons PlayVice decided on
        assert_eq!(get(game, "LARP_PROMPTS"), ["playstation"]);
        // larp's opt-in, chosen in the box
        assert_eq!(get(game, "LARP_TITLE_TEXTURES_IN_HEAPS"), ["1"]);
        // the layer's own frame counter, from the start
        assert_eq!(get(game, "LARP_PERF_OVERLAY"), ["mini"]);
        // left to larp: the variables are not passed
        c.cnf.prompts = "auto".into();
        c.cnf.panel = String::new();
        assert!(get(plan(&c, "cnf-rc-x").unwrap().last().unwrap(), "LARP_PROMPTS").is_empty());
        assert!(get(plan(&c, "cnf-rc-x").unwrap().last().unwrap(), "LARP_PERF_OVERLAY").is_empty());
        assert_eq!(get(game, "LARP_DSTORAGE_WORKERS"), ["8"]);
        // with the box untouched a start has neither variable of the preset beyond its own default
        c.cnf = Default::default();
        let steps = plan(&c, "cnf-rc-x").unwrap();
        assert!(get(steps.last().unwrap(), "LARP_TEXTURE_DETAIL").is_empty());
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn the_release_candidate_is_a_card_of_its_own() {
        let root = std::env::temp_dir().join(format!("playvice-rc-test-{}", std::process::id()));
        let mut c = ctx(Os::Linux);
        c.root = root.clone();
        c.game_dir = root.join("game");
        for d in ["layers/cnf-rc/bin/shader-replace", "layers/cnf-130/bin", "data/cnf-130/data/7952987A"] {
            std::fs::create_dir_all(root.join(d)).unwrap();
        }
        // v1.3.0's settings: a saved frame rate is not overruled, for it and for the card that copies them
        std::fs::write(root.join("data/cnf-130/data/7952987A/settings.ini"), "frame_rate=30\n").unwrap();
        let get = |st: &Step, k: &str| st.env.iter().filter(|(a, _)| a == k).map(|(_, v)| v.clone()).collect::<Vec<_>>();
        let steps = plan(&c, "cnf-rc-s").unwrap();
        // its saves, settings and caches start as a copy of v1.3.0's, once
        let (seed, game) = (&steps[steps.len() - 2], steps.last().unwrap());
        assert!(seed.args[3].ends_with("data/cnf-rc") && seed.args[4].ends_with("data/cnf-rc-s") && seed.args[5] == "1");
        assert!(matches!(seed.via, Via::Script) && seed.args.len() == 8);
        assert!(seed.args[6].ends_with("data/cnf-130") && seed.args[7].ends_with("data/cnf-130-s"));
        assert!(seed.marker.as_ref().unwrap().0.ends_with("data/cnf-rc-s/seeded.txt"));
        // the game through a batch file that keeps its output: its own program, shaders, caches and data
        assert_eq!(game.label, "LarpCity 1.3.1 RC4 (Series S)");
        assert_eq!((game.exe.to_str(), game.args[0].as_str()), (Some("cmd.exe"), "/c"));
        assert!(game.args[1].ends_with("data\\cnf-rc\\logs\\start-cnf-rc-s.cmd"));
        let batch = std::fs::read_to_string(root.join("data/cnf-rc/logs/start-cnf-rc-s.cmd")).unwrap();
        let start = batch.lines().nth(1).unwrap();
        assert!(
            start.contains("layers\\cnf-rc\\bin\\larp-linux.exe\" run ")
                && start.contains(" --execute --console series-s > \"Z:")
        );
        assert!(start.contains("data\\cnf-rc\\logs\\play-cnf-rc-s-") && start.ends_with(".log\" 2>&1"));
        assert!(get(game, "LARP_SHADER_REPLACE")[0].ends_with("layers\\cnf-rc\\bin\\shader-replace"));
        assert!(get(game, "LARP_CACHE_DIR")[0].ends_with("data\\cnf-rc\\cache"));
        assert!(get(game, "LARP_DATA_DIR")[0].ends_with("data\\cnf-rc\\data"));
        assert!(get(game, "LARP_FRAME_RATE").is_empty());
        assert!(get(game, "LARP_LOG_FILE").is_empty() && get(game, "LARP_JOBPOOL_SCALE").is_empty());
        assert_eq!(get(game, "VKD3D_CONFIG"), ["pipeline_library_app_cache"]);
        // an NVIDIA card: larp is answered 2048 MiB for the driver's shader heap
        assert_eq!(get(game, "DXVK_NVAPI_DRS_SETTINGS"), ["0x1ABC0F=0x80000000"]);
        // Series X: no console argument
        let steps = plan(&c, "cnf-rc-x").unwrap();
        let batch = std::fs::read_to_string(root.join("data/cnf-rc/logs/start-cnf-rc-x.cmd")).unwrap();
        assert!(!batch.contains("--console") && steps.last().unwrap().args[1].ends_with("start-cnf-rc-x.cmd"));
        // a later release's card: its own program and data folder; larp's option only when chosen
        let steps = plan(&c, "cnf-1-3-1-s").unwrap();
        assert_eq!(steps.len(), 2);
        let game = steps.last().unwrap();
        assert!(
            game.label == "LarpCity 1.3.1 (Series S)" && game.args[1].ends_with("data\\cnf-1-3-1\\logs\\start-cnf-1-3-1-s.cmd")
        );
        let batch = std::fs::read_to_string(root.join("data/cnf-1-3-1/logs/start-cnf-1-3-1-s.cmd")).unwrap();
        assert!(
            batch.contains("layers\\cnf-1-3-1\\bin\\larp-linux.exe\" run ")
                && batch.contains("data\\cnf-1-3-1\\logs\\play-cnf-1-3-1-s-")
        );
        assert!(get(game, "LARP_CACHE_DIR")[0].ends_with("data\\cnf-1-3-1\\cache"));
        assert!(get(game, "LARP_DATA_DIR")[0].ends_with("data\\cnf-1-3-1\\data"));
        assert!(get(game, "LARP_FRAME_RATE").is_empty());
        assert!(get(game, "LARP_TITLE_TEXTURES_IN_HEAPS").is_empty());
        c.cnf.heaps = true;
        assert_eq!(get(plan(&c, "cnf-1-3-1-x").unwrap().last().unwrap(), "LARP_TITLE_TEXTURES_IN_HEAPS"), ["1"]);
        assert_eq!(get(plan(&c, "cnf-rc-x").unwrap().last().unwrap(), "LARP_TITLE_TEXTURES_IN_HEAPS"), ["1"]);
        assert_eq!(crate::run::shared_data("cnf-1-3-1-s"), Some("cnf-1-3-1"));
        // on Windows: the program for the card, with no copy step
        let mut w = ctx(Os::Windows);
        (w.root, w.game_dir, w.gpu.vendor) = (root.clone(), root.join("game"), Vendor::Amd);
        w.cnf.heaps = true;
        std::fs::create_dir_all(root.join("layers/cnf-1-3-1/bin/shader-replace-amd")).unwrap();
        let steps = plan(&w, "cnf-1-3-1-s").unwrap();
        let game = steps.last().unwrap();
        assert!(steps.len() == 1 && game.exe.ends_with("layers/cnf-1-3-1/bin/larp-amd.exe"));
        assert_eq!(game.args[game.args.len() - 4..], ["--console", "series-s", "--", "-skipToIIS"]);
        assert!(
            get(game, "LARP_CACHE_DIR")[0].ends_with("cnf-1-3-1/cache") && get(game, "LARP_TITLE_TEXTURES_IN_HEAPS").is_empty()
        );
        assert!(get(game, "LARP_SHADER_REPLACE")[0].ends_with("shader-replace-amd"));
        w.gpu.vendor = Vendor::Nvidia;
        assert!(plan(&w, "cnf-1-3-1-x").unwrap().last().unwrap().exe.ends_with("layers/cnf-1-3-1/bin/larp.exe"));
        // there without its folder too: a first Play builds it
        assert!(all(&root, None).0.iter().any(|l| l.id == "cnf-vodkac-s"));
        // its cards show only with its folder; one data folder for both
        let shown = |root: &Path| all(root, None).0.iter().any(|l| l.id == "cnf-rc-s");
        assert!(!shown(&root));
        std::fs::write(root.join("layers/cnf-rc/bin/larp-linux.exe"), "").unwrap();
        assert!(shown(&root));
        assert_eq!(crate::run::shared_data("cnf-rc-x"), Some("cnf-rc"));
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn the_windows_release_candidate_is_built_here_and_starts_with_the_1_3_0_saves() {
        let root = std::env::temp_dir().join(format!("playvice-131-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let title = root.join("data").join("cnf-130").join("data").join("7952987A");
        std::fs::create_dir_all(title.join("saves")).unwrap();
        std::fs::create_dir_all(title.join("temp")).unwrap();
        std::fs::write(title.join("saves").join("slot1"), "save").unwrap();
        std::fs::write(title.join("settings.ini"), "[picture]\nframe_rate = 30\n").unwrap();
        std::fs::write(title.join("crashes.log"), "old").unwrap();
        let mut c = ctx(Os::Windows);
        c.root = root.clone();
        let steps = plan(&c, "cnf-131-x").unwrap();
        let game = steps.last().unwrap();
        assert_eq!(game.label, "LarpCity 1.3.1 RC4 (Series X)");
        assert!(game.exe.ends_with("layers/cnf-131/bin/larp.exe"), "{}", game.exe.display());
        assert!(!game.args.iter().any(|a| a == "series-s"));
        // its own data folder, begun as a copy of the 1.3.0 card's saves and settings; the frame cap of that file stays
        let own = root.join("data").join("cnf-131").join("data").join("7952987A");
        assert_eq!(std::fs::read_to_string(own.join("saves").join("slot1")).unwrap(), "save");
        assert!(own.join("settings.ini").is_file() && !own.join("crashes.log").exists() && !own.join("temp").exists());
        assert!(title.join("crashes.log").is_file());
        assert!(!game.env.iter().any(|(k, _)| k == "LARP_FRAME_RATE"), "{:?}", game.env);
        // a second start copies nothing over what the card has by then
        std::fs::write(own.join("saves").join("slot1"), "newer").unwrap();
        plan(&c, "cnf-131-x").unwrap();
        assert_eq!(std::fs::read_to_string(own.join("saves").join("slot1")).unwrap(), "newer");
        // built by build-all.ps1's part cnf-131, for the card; not on Linux
        let st = build_step_with(&c, "cnf-131-s", PathBuf::from("powershell.exe")).unwrap();
        assert!(st.args.windows(2).any(|w| w[0] == "-Only" && w[1] == "cnf-131"), "{:?}", st.args);
        assert!(build_step_with(&ctx(Os::Linux), "cnf-131-s", PathBuf::from("/bin/bash")).is_none());
        let l = LAYERS.iter().find(|l| l.id == "cnf-131-s").unwrap();
        assert_eq!(l.file_on(Os::Windows, Vendor::Amd), "cnf-131/bin/larp-amd.exe");
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn leila_starts_as_a_larp_card_with_its_own_names() {
        let root = std::env::temp_dir().join(format!("playvice-leila-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let mut c = ctx(Os::Linux);
        c.root = root.clone();
        let steps = plan(&c, "leila-s").unwrap();
        let game = steps.last().unwrap();
        assert_eq!(game.label, "Leila 2.1.0 (Series S)");
        let has = |k: &str| game.env.iter().any(|(n, _)| n == k);
        assert!(has("LEILA_DATA_DIR") && has("LEILA_CACHE_DIR") && has("LEILA_SHADER_REPLACE"));
        assert!(!game.env.iter().any(|(n, _)| n.starts_with("LARP_")), "{:?}", game.env);
        assert!(game.env.iter().any(|(n, v)| n == "LEILA_DATA_DIR" && v.ends_with("leila\\data")), "{:?}", game.env);
        // no seed from another card
        assert_eq!(steps.len(), 1);
        // built by the part leila on both systems: the release sources.txt names, or a newer one that was found
        let st = build_step_with(&c, "leila-x", PathBuf::from("/bin/bash")).unwrap();
        assert_eq!(tail(&st, 3)[..2], ["--only", "leila"]);
        assert!(!st.env.iter().any(|(n, _)| n == "PLAY_LEILA_COMMIT"));
        c.newest = vec![(
            "leila",
            crate::larp::Release {
                tag: "v2.2.0".into(),
                commit: "d".repeat(40),
                version: crate::larp::Version::new(2, 2, 0, None),
            },
        )];
        for (os, shell) in [(Os::Windows, "powershell.exe"), (Os::Linux, "bash")] {
            c.os = os;
            let st = build_step_with(&c, "leila-s", shell.into()).unwrap();
            let value = |k: &str| st.env.iter().find(|(n, _)| n == k).map(|(_, v)| v.as_str());
            assert!(st.args.iter().any(|a| a == "leila") && st.args.iter().any(|a| a.contains("build-all")), "{:?}", st.args);
            assert_eq!(
                (value("PLAY_LEILA_COMMIT"), value("PLAY_LEILA_NAME")),
                (Some("d".repeat(40).as_str()), Some("Leila 2.2.0"))
            );
        }
        // a LarpCity card is not told about Leila
        assert!(!build_step_with(&c, "cnf-1-3-1-s", "bash".into()).unwrap().env.iter().any(|(n, _)| n == "PLAY_LEILA_COMMIT"));
        c.os = Os::Linux;
        assert_eq!(plan(&c, "leila-s").unwrap().last().unwrap().label, "Leila 2.2.0 (Series S)");
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn vodka_starts_as_a_larp_card_with_its_own_program() {
        let root = std::env::temp_dir().join(format!("playvice-vodka-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        for os in [Os::Linux, Os::Windows] {
            let mut c = ctx(os);
            c.root = root.clone();
            let steps = plan(&c, "cnf-vodka-s").unwrap();
            // no seed from another card: a save comes over as for any build
            assert_eq!(steps.len(), 1);
            let game = &steps[0];
            assert_eq!(game.label, "Vodka 0.6.3 (Series S)");
            assert_eq!(game.watch.as_deref(), Some("vodka.exe"));
            let value = |k: &str| game.env.iter().find(|(n, _)| n == k).map(|(_, v)| v.replace('\\', "/"));
            assert!(value("LARP_DATA_DIR").is_some_and(|v| v.ends_with("data/cnf-vodka/data")), "{:?}", game.env);
            assert!(value("LARP_CACHE_DIR").is_some_and(|v| v.ends_with("data/cnf-vodka/cache")), "{:?}", game.env);
            if os == Os::Windows {
                assert!(game.exe.ends_with("layers/cnf-vodka/bin/vodka.exe"), "{:?}", game.exe);
                assert!(game.args.windows(2).any(|w| w == ["--console", "series-s"]));
                assert!(value("LARP_DLSS_PATH").is_some_and(|v| v.ends_with("cnf-vodka/bin/dlss")));
                assert!(!plan(&c, "cnf-vodka-x").unwrap()[0].args.iter().any(|a| a == "series-s"));
            } else {
                assert!(value("LARP_SHADER_REPLACE").is_some_and(|v| v.ends_with("cnf-vodka/bin/shader-replace")));
                // DLSS is there: larp's defaults, without the one whose variable Vodka reads another way
                for f in ["nvngx_dlss.dll", "nvngx_dlssg.dll"] {
                    let dlss = root.join("layers/cnf-vodka/bin/dlss");
                    std::fs::create_dir_all(&dlss).unwrap();
                    std::fs::write(dlss.join(f), "x").unwrap();
                }
                let again = plan(&c, "cnf-vodka-s").unwrap();
                let has = |k: &str| again[0].env.iter().any(|(n, _)| n == k);
                // no frame generation by DLSS without Streamline, which Vodka's goes through
                assert!(
                    has("LARP_UPSCALER") && !has("LARP_FRAME_GENERATOR") && !has("LARP_UPSCALER_SCALE") && !has("LARP_FSR_PATH"),
                    "{:?}",
                    again[0].env
                );
                let bin = root.join("layers/cnf-vodka/bin");
                std::fs::create_dir_all(bin.join("streamline")).unwrap();
                std::fs::create_dir_all(bin.join("fsr")).unwrap();
                std::fs::write(bin.join("streamline/sl.interposer.dll"), "x").unwrap();
                let again = plan(&c, "cnf-vodka-s").unwrap();
                let value = |k: &str| again[0].env.iter().find(|(n, _)| n == k).map(|(_, v)| v.replace('\\', "/"));
                assert_eq!(value("LARP_FRAME_GENERATOR").as_deref(), Some("dlss"), "{:?}", again[0].env);
                assert!(value("LARP_FSR_PATH").is_some_and(|v| v.ends_with("cnf-vodka/bin/fsr")), "{:?}", again[0].env);
            }
            // its source is gone: no script builds it, and no uninstall takes it
            assert!(build_step_with(&c, "cnf-vodka-x", PathBuf::from("x")).is_none());
        }
        // a data folder and a line of its own: its pipelines are not another build's
        assert_eq!(crate::run::shared_data("cnf-vodka-x"), Some("cnf-vodka"));
        assert_eq!(crate::follow::Line::of("cnf-vodka"), crate::follow::Line::Vodka);
        assert!(larp_like("cnf-vodka-s") && crate::larp::of(&[], "cnf-vodka-s").is_none());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn the_ready_forks_start_with_their_own_program_and_names() {
        let root = std::env::temp_dir().join(format!("playvice-ready-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        for (card, folder, exe, pre, label) in [
            ("cnf-vodkac", "cnf-vodkac", "vodka-continued.exe", "LARP", "Vodka Continued 1.1.5"),
            ("cnf-suspect", "cnf-suspect", "suspect-classic.exe", "SUSPECT", "VIctory Suspect 3.3.1"),
        ] {
            let bin = root.join("layers").join(folder).join("bin");
            for f in ["dlss/nvngx_dlss.dll", "streamline/sl.interposer.dll", "fsr/x"] {
                std::fs::create_dir_all(bin.join(f).parent().unwrap()).unwrap();
                std::fs::write(bin.join(f), "x").unwrap();
            }
            for os in [Os::Linux, Os::Windows] {
                let mut c = ctx(os);
                c.root = root.clone();
                let steps = plan(&c, &format!("{card}-s")).unwrap();
                let game = &steps[0];
                assert_eq!((steps.len(), game.watch.as_deref()), (1, Some(exe)));
                assert_eq!(game.label, format!("{label} (Series S)"));
                let value =
                    |k: &str| game.env.iter().find(|(n, _)| *n == format!("{pre}_{k}")).map(|(_, v)| v.replace('\\', "/"));
                assert!(value("DATA_DIR").is_some_and(|v| v.ends_with(&format!("data/{folder}/data"))), "{:?}", game.env);
                assert!(value("FSR_PATH").is_some_and(|v| v.ends_with(&format!("{folder}/bin/fsr"))), "{:?}", game.env);
                // they size their own reading, and have no word of larp's for the trainer
                assert!(value("DSTORAGE_WORKERS").is_none() && value("TRAINER").is_none());
                assert_eq!(value("SHADER_REPLACE").is_some(), card == "cnf-vodkac" && os == Os::Linux);
                if os == Os::Linux {
                    assert_eq!(value("FRAME_GENERATOR").as_deref(), Some("dlss"));
                } else {
                    assert_eq!(game.args[2..], ["--execute", "--console", "series-s"]);
                }
                // downloaded, so a PC without compilers is not asked for any
                let st = build_step_with(&c, &format!("{card}-x"), "x".into()).unwrap();
                assert!(st.args.iter().any(|a| a == folder) && !st.window);
                assert!(ready(&format!("{card}-x")) && larp_like(&format!("{card}-x")));
            }
            assert_eq!(crate::run::shared_data(&format!("{card}-x")), Some(folder));
        }
        // a release that came after: after a yes, and only then, the part is told the tag its makers gave it
        let mut c = ctx(Os::Windows);
        c.newest = vec![(
            "vodkac",
            crate::larp::Release {
                tag: "v1.1.6".into(),
                commit: "b".repeat(40),
                version: crate::larp::Version::new(1, 1, 6, None),
            },
        )];
        c.root = root.clone();
        let unasked = build_step_with(&c, "cnf-vodkac-s", "x".into()).unwrap();
        assert!(!unasked.env.iter().any(|(n, _)| n.starts_with("PLAY_VODKAC_")));
        crate::offer::choose(&c.root, "vodkac v1.1.6", true);
        let st = build_step_with(&c, "cnf-vodkac-s", "x".into()).unwrap();
        let value = |k: &str| st.env.iter().find(|(n, _)| n == k).map(|(_, v)| v.as_str());
        assert_eq!(
            (value("PLAY_VODKAC_TAG"), value("PLAY_VODKAC_NAME")),
            (Some("vodka-continued-1.1.6"), Some("Vodka Continued 1.1.6"))
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn pengvin_and_wingvin_open_their_own_window_on_an_amd_card_only() {
        let root = std::env::temp_dir().join(format!("playvice-apart-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        for (os, id, exe, settings) in [
            (Os::Linux, "pengvin", "layers/pengvin/bin/pengvin", "data/pengvin/config/PengVIn/config.toml"),
            (Os::Windows, "wingvin", "data/wingvin/app/WingVIn.exe", "data/wingvin/app/config.toml"),
        ] {
            let mut c = ctx(os);
            (c.root, c.game_dir) = (root.clone(), PathBuf::from(r#"D:\My "game"#));
            assert!(plan(&c, id).is_err_and(|e| e.contains("Radeon")), "not on this NVIDIA card");
            c.gpu.vendor = Vendor::Amd;
            assert!(plan(&c, id).is_err(), "not without its program");
            let exe = root.join(exe);
            std::fs::create_dir_all(exe.parent().unwrap()).unwrap();
            std::fs::write(&exe, "x").unwrap();
            let steps = plan(&c, id).unwrap();
            assert!(steps.len() == 1 && matches!(steps[0].via, Via::Native));
            assert_eq!((&steps[0].exe, steps[0].args.as_slice()), (&exe, ["gui".to_string()].as_slice()));
            let file = root.join(settings);
            assert_eq!(std::fs::read_to_string(&file).unwrap(), "game = \"D:\\\\My \\\"game\"\n");
            // the folder the player picked in its own window stays
            std::fs::write(&file, "game = 'E:\\other'\n[display]\n").unwrap();
            plan(&c, id).unwrap();
            assert!(std::fs::read_to_string(&file).unwrap().starts_with("game = 'E:"));
            assert!(!larp_like(id));
        }
        assert!(name_game("[display]\ngame = 1\n", "/g").is_some_and(|t| t.starts_with("game = \"/g\"\n[display]")));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_build_in_its_own_window_reads_the_keyboard_and_waits_when_it_fails() {
        let b = setup_batch(
            r"C:\Windows\powershell.exe",
            &s(&[
                "-File",
                r"C:\Users\A B\PlayVice\scripts\launcher\build-all.ps1",
                "-Only",
                "cnf-1-3-1",
                r"C:\Users\A B\PlayVice",
            ]),
        )
        .unwrap();
        assert!(b.contains("\"C:\\Windows\\powershell.exe\" -File \"C:\\Users\\A B\\PlayVice\\scripts\\launcher\\build-all.ps1\" -Only cnf-1-3-1 \"C:\\Users\\A B\\PlayVice\" <CON >CON 2>&1\r\n"), "{b}");
        assert!(b.contains("pause <CON >CON") && b.ends_with("exit /b 1\r\n"));
        assert!(setup_batch("p.exe", &s(&["100%"])).is_none());
    }

    #[test]
    fn a_batch_file_quotes_what_it_must_and_refuses_what_it_cannot() {
        let b =
            cmd_batch("Z:\\a b\\larp.exe", &["run".into(), "Z:\\g (1)\\game.exe".into(), "--execute".into()], "Z:\\l\\play.log")
                .unwrap();
        assert_eq!(
            b.lines().nth(1).unwrap(),
            "\"Z:\\a b\\larp.exe\" run \"Z:\\g (1)\\game.exe\" --execute > \"Z:\\l\\play.log\" 2>&1"
        );
        assert!(b.ends_with("exit /b %LARP_RC%\r\n"));
        assert!(cmd_batch("Z:\\larp.exe", &["100%".into()], "Z:\\l.log").is_none());
        assert!(cmd_batch("Z:\\larp.exe", &["a\"b".into()], "Z:\\l.log").is_none());
    }

    #[test]
    fn a_windows_build_is_told_the_card() {
        let mut c = ctx(Os::Windows);
        let card = |st: &Step| st.env.iter().find(|(k, _)| k == "PLAY_CARD").map(|(_, v)| v.clone());
        assert_eq!(card(&build_step_with(&c, "cnf-1-3-1-s", "powershell.exe".into()).unwrap()), Some("nvidia".into()));
        c.gpu.vendor = Vendor::Amd;
        assert_eq!(card(&build_step_with(&c, "cnf-1-3-1-s", "powershell.exe".into()).unwrap()), Some("amd".into()));
    }
}
