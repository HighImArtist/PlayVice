//! Leila on its own card: its engine started by PlayVice the way a LarpCity card is, without Leila's launcher, and
//! kept at Leila's newest release.
//!
//! Leila's engine is larp renamed, with Leila's patches. PlayVice builds it from Leila's source (the part leila of
//! build-all) into layers/leila. On Windows a Leila that is already installed is used where it stands instead: its
//! engine until PlayVice has built one, and its pipelines, saves and settings (its `cache` and `data`) always, so
//! nothing is compiled or set up a second time.
//!
//! Leila names its releases with tags as larp does (`v2.1.0`). They are read at each start. A release after the
//! engine that is here is the player's choice (offer.rs: Play asks once and says what can go wrong); after a yes it
//! is built on that Play, once, and takes the engine's place when its build ends well. A build that fails leaves
//! the engine that was there, and the game starts with it.

use std::path::{Path, PathBuf};

use crate::installs::{Install, Kind};
use crate::larp::{Flavor, Release, Version};

pub const REPO: &str = "https://github.com/tshadofr/Leila";

/// The release the part leila builds when no newer one is known (sources.txt names its commit).
pub const BASE: Version = Version::new(2, 1, 0, None);

/// A fork whose card is kept at its newest release: Leila, and Vodka. Both name their releases with tags as larp
/// does, and both have one engine here, which a newer release replaces when its build ends well.
pub struct Line {
    /// The word in its file names and in the line of an answer: "leila".
    pub key: &'static str,
    pub name: &'static str,
    pub repo: &'static str,
    /// The release its part of build-all builds when no newer one is known (sources.txt names its commit).
    pub base: Version,
    /// Its folder in layers/, and its program in that folder's bin.
    pub folder: &'static str,
    pub exe: &'static str,
}

pub static LEILA: Line = Line {
    key: "leila",
    name: "Leila",
    repo: REPO,
    base: BASE,
    folder: "leila",
    exe: "leila.exe",
};
pub static VODKA: Line = Line {
    key: "vodka",
    name: "Vodka",
    repo: "https://github.com/skuza-oss/vodka",
    base: Version::new(0, 6, 3, None),
    folder: "cnf-vodka",
    exe: "vodka.exe",
};
pub static LINES: [&Line; 2] = [&LEILA, &VODKA];

/// Whether a card is Leila's.
pub fn is(id: &str) -> bool {
    id == "leila-s" || id == "leila-x"
}

/// The fork a card follows the releases of, if it is such a card.
pub fn line(id: &str) -> Option<&'static Line> {
    match id {
        "leila-s" | "leila-x" => Some(&LEILA),
        "cnf-vodka-s" | "cnf-vodka-x" => Some(&VODKA),
        _ => None,
    }
}

fn newest_of(known: Vec<Release>, base: Version) -> Option<Release> {
    let last = Version::new(0, 0, 0, None).rc;
    known
        .into_iter()
        .filter(|r| r.version.rc == last && r.version > base)
        .max_by_key(|r| r.version)
}

impl Line {
    /// Its releases, asked of its repository. An error says why there is no answer.
    pub fn check(&self) -> Result<Vec<Release>, String> {
        crate::larp::check_at(self.repo, Flavor::Plain).ok_or_else(|| {
            format!(
                "{}'s releases could not be read (no Git on this PC, or no network)",
                self.name
            )
        })
    }

    fn file(&self, root: &Path) -> PathBuf {
        root.join("data").join(format!("{}-releases.txt", self.key))
    }

    /// Keeps what a look found (data/leila-releases.txt, data/vodka-releases.txt). True when something is new.
    pub fn remember(&self, root: &Path, found: &[Release]) -> bool {
        crate::larp::remember_in(&self.file(root), Flavor::Plain, found)
    }

    /// The release the card follows: the newest one after the release PlayVice builds by itself. Release
    /// candidates are passed over.
    pub fn newest(&self, root: &Path) -> Option<Release> {
        newest_of(
            crate::larp::load_from(&self.file(root), Flavor::Plain),
            self.base,
        )
    }

    fn record(&self, root: &Path, key: &str) -> Option<String> {
        let text = std::fs::read_to_string(root.join("layers").join(self.folder).join("BUILD.txt"))
            .ok()?;
        text.lines()
            .find_map(|l| l.strip_prefix(key)?.strip_prefix(':'))
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty())
    }

    /// The commit of its source the engine in layers/ was built from.
    pub fn built(&self, root: &Path) -> Option<String> {
        self.record(root, "commit")
    }

    /// Whether PlayVice's own build of its engine is here.
    pub fn own(&self, root: &Path) -> bool {
        root.join("layers")
            .join(self.folder)
            .join("bin")
            .join(self.exe)
            .is_file()
    }

    fn tried_file(&self, root: &Path) -> PathBuf {
        root.join("data").join(format!("{}-update.txt", self.key))
    }

    /// Whether a release is still to be built: it is not the engine in layers/, and its build was not tried yet.
    pub fn due(&self, root: &Path, r: &Release) -> bool {
        self.built(root).as_deref() != Some(r.commit.as_str())
            && std::fs::read_to_string(self.tried_file(root))
                .ok()
                .as_deref()
                .map(str::trim)
                != Some(r.commit.as_str())
    }

    /// The line of the player's answer about a release (offer.rs): "leila v2.2.0".
    pub fn offer_key(&self, r: &Release) -> String {
        format!("{} {}", self.key, r.tag)
    }

    /// Whether a release is built on this Play: it is due and the player said yes to it (offer.rs).
    pub fn wanted(&self, root: &Path, r: &Release) -> bool {
        self.due(root, r) && crate::offer::choice(root, &self.offer_key(r)) == Some(true)
    }

    /// Notes that a release's build was started, so that one that fails is not started at every Play.
    pub fn tried(&self, root: &Path, r: &Release) {
        let _ = std::fs::create_dir_all(root.join("data"))
            .and_then(|_| std::fs::write(self.tried_file(root), &r.commit));
    }

    /// Forgets that note: the build was stopped by the player, not by a fault.
    pub fn untried(&self, root: &Path) {
        let _ = std::fs::remove_file(self.tried_file(root));
    }

    /// The version on the card: the engine that is here, else the one a first Play builds.
    pub fn version(&self, root: &Path, newest: Option<&Release>) -> String {
        match (self.own(root), self.built(root), newest) {
            // PlayVice's own build: what its record says ("fork: Leila 2.2.0")
            (true, Some(commit), Some(r)) if commit == r.commit => r.version.text(),
            (true, _, _) => self
                .record(root, "fork")
                .and_then(|n| n.strip_prefix(self.name).map(|v| v.trim().to_string()))
                .filter(|v| !v.is_empty())
                .unwrap_or_else(|| self.base.text()),
            (false, _, Some(r)) => r.version.text(),
            (false, _, None) => self.base.text(),
        }
    }

    /// The end of the card's note: what is out, and what the player said to it.
    fn update_note(&self, root: &Path, pending: Option<&Release>) -> String {
        let name = self.name;
        match pending {
            Some(r) => match crate::offer::choice(root, &self.offer_key(r)) {
                Some(true) => format!(
                    "; {name} {} is out and is built on the next Play",
                    r.version.text()
                ),
                Some(false) => format!("; {name} {} is out (you skipped it)", r.version.text()),
                None => format!(
                    "; {name} {} is out: Play asks whether to update",
                    r.version.text()
                ),
            },
            None => format!("; follows {name}'s releases"),
        }
    }
}

/// The folder Leila's engine is started from: PlayVice's own build, else the engine of a Leila install.
pub fn bin(root: &Path, installs: &[Install]) -> Option<PathBuf> {
    let own = root.join("layers").join("leila").join("bin");
    if own.join("leila.exe").is_file() {
        return Some(own);
    }
    home(installs).map(|a| a.root.join("engine")).filter(|e| e.join("leila.exe").is_file())
}

/// The Leila install whose pipelines, saves and settings the card uses.
pub fn home(installs: &[Install]) -> Option<&Install> {
    installs.iter().find(|a| a.kind == Kind::Leila)
}

fn leak(s: String) -> &'static str {
    Box::leak(s.into_boxed_str())
}

/// Leila's cards as this PC has them: the version they are at, where their engine and files are, and on which
/// system they start.
pub fn dress(
    layers: &mut [crate::layers::Layer],
    root: &Path,
    installs: &[Install],
    newest: Option<&Release>,
) {
    let version = LEILA.version(root, newest);
    let own = LEILA.own(root);
    let pending = newest.filter(|r| (own || home(installs).is_some()) && LEILA.due(root, r));
    let at = match (home(installs), own) {
        (Some(a), true) => format!("started by PlayVice itself, with the pipelines, saves and settings of your Leila install ({})", a.root.display()),
        (Some(a), false) => format!("your Leila install, started by PlayVice itself where it stands, with its pipelines, saves and settings ({})", a.root.display()),
        (None, true) => "larp with Leila's patches, started by PlayVice itself; its own caches, log and saves".to_string(),
        (None, false) => "larp with Leila's patches, built from its source on a first Play; its own caches, log and saves".to_string(),
    };
    let update = LEILA.update_note(root, pending);
    for l in layers.iter_mut().filter(|l| is(l.id)) {
        let (console, cards) = if l.id.ends_with("-s") { ("Series S", "for 6 to 12 GB cards") } else { ("Series X", "for 16 GB cards and more") };
        l.label = leak(format!("Leila {version}, {console}"));
        l.note = leak(format!("{at}{update}; {cards}"));
    }
}

/// Vodka's cards as this PC has them: the version they are at, and what is out.
pub fn dress_vodka(layers: &mut [crate::layers::Layer], root: &Path, newest: Option<&Release>) {
    let version = VODKA.version(root, newest);
    let update = VODKA.update_note(
        root,
        newest.filter(|r| VODKA.own(root) && VODKA.due(root, r)),
    );
    for l in layers
        .iter_mut()
        .filter(|l| line(l.id).is_some_and(|f| f.key == VODKA.key))
    {
        let (console, cards) = if l.id.ends_with("-s") {
            ("Series S", "for 6 to 12 GB cards")
        } else {
            ("Series X", "for 16 GB cards and more")
        };
        l.label = leak(format!("Vodka {version}, {console}"));
        l.note = leak(format!(
            "Vodka v{version}, a fork of larp for NVIDIA cards, built from its source on a first Play; its own caches, log and saves{update}; {cards}"
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn release(tag: &str, commit: &str) -> Release {
        Release { tag: tag.into(), commit: commit.repeat(40), version: crate::larp::parse_tag(tag).unwrap().0 }
    }

    #[test]
    fn the_card_follows_the_newest_release_after_the_one_playvice_builds() {
        assert_eq!(
            newest_of(
                vec![
                    release("v1.0.0", "a"),
                    release("v2.0.0", "b"),
                    release("v2.1.0", "c")
                ],
                BASE
            ),
            None
        );
        let found = vec![
            release("v2.1.0", "c"),
            release("v2.2.0", "d"),
            release("v2.1.1", "e"),
            release("v2.3.0-rc.1", "f"),
        ];
        assert_eq!(
            newest_of(found.clone(), BASE).map(|r| r.tag),
            Some("v2.2.0".to_string())
        );
        // Vodka's numbers are lower than Leila's: its own base counts
        assert_eq!(
            newest_of(
                vec![
                    release("v0.6.3", "a"),
                    release("v0.6.4", "b"),
                    release("v0.7.0-rc.1", "c")
                ],
                VODKA.base
            )
            .map(|r| r.tag),
            Some("v0.6.4".to_string())
        );
        assert_eq!(
            newest_of(
                vec![release("v0.6.2", "a"), release("v0.6.3", "b")],
                VODKA.base
            ),
            None
        );
        assert_eq!(
            (
                line("leila-x").map(|l| l.key),
                line("cnf-vodka-s").map(|l| l.key),
                line("cnf-1-3-1-s").map(|l| l.key)
            ),
            (Some("leila"), Some("vodka"), None)
        );
    }

    #[test]
    fn a_release_is_built_once_and_the_engine_here_names_the_card() {
        let root = std::env::temp_dir().join(format!("playvice-leila-due-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let layer = root.join("layers").join("leila");
        std::fs::create_dir_all(layer.join("bin")).unwrap();
        let r = release("v2.2.0", "d");
        // nothing here yet: the card names what a first Play builds
        assert_eq!(
            (LEILA.version(&root, None), LEILA.version(&root, Some(&r))),
            ("2.1.0".to_string(), "2.2.0".to_string())
        );
        // the engine of 2.1.0 is here: 2.2.0 is due, until its build was tried
        std::fs::write(layer.join("bin").join("leila.exe"), "x").unwrap();
        std::fs::write(
            layer.join("BUILD.txt"),
            format!(
                "fork: Leila 2.1.0\naddress: {REPO}\ncommit: {}\n",
                "c".repeat(40)
            ),
        )
        .unwrap();
        assert_eq!(LEILA.version(&root, Some(&r)), "2.1.0");
        assert!(LEILA.due(&root, &r));
        LEILA.tried(&root, &r);
        assert!(!LEILA.due(&root, &r));
        // stopped by the player: it is tried again
        LEILA.untried(&root);
        assert!(LEILA.due(&root, &r));
        // built: nothing is due, and the card names it
        std::fs::write(
            layer.join("BUILD.txt"),
            format!(
                "fork: Leila 2.2.0\naddress: {REPO}\ncommit: {}\n",
                "d".repeat(40)
            ),
        )
        .unwrap();
        assert!(!LEILA.due(&root, &r));
        assert_eq!(LEILA.version(&root, Some(&r)), "2.2.0");
        // a Leila install: its engine until PlayVice has one of its own
        let install = Install { stem: "own-leila-1".into(), kind: Kind::Leila, root: root.join("Leila"), found: true };
        std::fs::create_dir_all(install.root.join("engine")).unwrap();
        std::fs::write(install.root.join("engine").join("leila.exe"), "x").unwrap();
        assert_eq!(bin(&root, std::slice::from_ref(&install)), Some(layer.join("bin")));
        std::fs::remove_file(layer.join("bin").join("leila.exe")).unwrap();
        assert_eq!(bin(&root, std::slice::from_ref(&install)), Some(install.root.join("engine")));
        assert_eq!(bin(&root, &[]), None);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn vodka_s_card_follows_its_releases_with_its_own_files() {
        let root = std::env::temp_dir().join(format!("playvice-vodka-due-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let layer = root.join("layers").join("cnf-vodka");
        std::fs::create_dir_all(layer.join("bin")).unwrap();
        std::fs::write(layer.join("bin").join("vodka.exe"), "x").unwrap();
        std::fs::write(
            layer.join("BUILD.txt"),
            format!(
                "fork: Vodka 0.6.3\naddress: {}\ncommit: {}\n",
                VODKA.repo,
                "a".repeat(40)
            ),
        )
        .unwrap();
        let r = release("v0.6.4", "b");
        assert!(VODKA.remember(&root, std::slice::from_ref(&r)));
        assert_eq!(VODKA.newest(&root), Some(r.clone()));
        // Leila's list is another file
        assert_eq!(LEILA.newest(&root), None);
        assert_eq!(
            (
                VODKA.version(&root, Some(&r)),
                VODKA.due(&root, &r),
                VODKA.offer_key(&r)
            ),
            ("0.6.3".to_string(), true, "vodka v0.6.4".to_string())
        );
        assert!(!VODKA.wanted(&root, &r));
        crate::offer::choose(&root, &VODKA.offer_key(&r), true);
        assert!(VODKA.wanted(&root, &r));
        let mut cards: Vec<crate::layers::Layer> = crate::layers::LAYERS
            .iter()
            .filter(|l| l.id.starts_with("cnf-vodka"))
            .cloned()
            .collect();
        dress_vodka(&mut cards, &root, Some(&r));
        assert_eq!(cards[0].label, "Vodka 0.6.3, Series S");
        assert!(
            cards[0]
                .note
                .contains("Vodka 0.6.4 is out and is built on the next Play")
        );
        std::fs::write(
            layer.join("BUILD.txt"),
            format!(
                "fork: Vodka 0.6.4\naddress: {}\ncommit: {}\n",
                VODKA.repo,
                "b".repeat(40)
            ),
        )
        .unwrap();
        assert_eq!(
            (VODKA.version(&root, Some(&r)), VODKA.due(&root, &r)),
            ("0.6.4".to_string(), false)
        );
        let _ = std::fs::remove_dir_all(&root);
    }
}
