//! The forks whose cards are kept at their newest release: LarpCity, Vodka Continued, VIctory Suspect and Leila. Each has one
//! engine here, the program its makers publish, which PlayVice starts itself, without their launcher.
//!
//! Leila's download is one program, her launcher with the engine inside: PlayVice takes the engine out (unpack.rs) into
//! layers/leila. On Windows a Leila that is already installed is used where it stands instead: its engine until PlayVice
//! has its own, and its pipelines, saves and settings (its `cache` and `data`) always, so nothing is set up a second time.
//!
//! The releases are read at each start (releases.rs). One after the engine that is here is the player's choice (offer.rs:
//! Play asks once and says what can go wrong); after a yes it is downloaded on that Play and takes the engine's place. A
//! download that fails leaves the engine that was there, and the game starts with it. An engine older than the release
//! PlayVice itself names (sources.txt) is brought up to that one at its next Play.

use std::path::{Path, PathBuf};

use crate::installs::{Install, Kind};
use crate::releases::{self, Release, Version};

pub const REPO: &str = "https://github.com/tshadofr/Leila";

/// A fork with one engine here.
pub struct Line {
    /// The word in its file names and in the line of an answer: "leila".
    pub key: &'static str,
    pub name: &'static str,
    /// Where its source is: the first that answers is asked for its releases.
    pub repos: &'static [&'static str],
    /// What its release tags begin with, before the number.
    pub tags: &'static str,
    /// The release its part of build-all takes when no newer one is known (sources.txt names it).
    pub base: Version,
    /// Its folder in layers/, and its program in that folder's bin.
    pub folder: &'static str,
    pub exe: &'static str,
    /// What the card says it is.
    pub about: &'static str,
}

pub static LARPCITY: Line = Line {
    key: "larpcity",
    name: "LarpCity",
    repos: &["https://git.larpcity.xyz/larpcity/larp"],
    tags: "v",
    base: Version::new(1, 4, 3, None),
    folder: "cnf-larpcity",
    exe: "larp.exe",
    about: "larp itself, which the forks come from",
};
pub static LEILA: Line = Line {
    key: "leila",
    name: "Leila",
    repos: &[REPO],
    tags: "v",
    base: Version::new(2, 5, 1, None),
    folder: "leila",
    exe: "leila.exe",
    about: "larp with Leila's patches",
};
pub static VODKAC: Line = Line {
    key: "vodkac",
    name: "Vodka Continued",
    repos: &["https://git.gtahub.st/ClemEsBot1/vodka-continued"],
    tags: "vodka-continued-",
    base: Version::new(1, 1, 5, None),
    folder: "cnf-vodkac",
    exe: "vodka-continued.exe",
    about: "Vodka, kept going by the community",
};
pub static SUSPECT: Line = Line {
    key: "suspect",
    name: "VIctory Suspect",
    repos: &["https://github.com/DKSus17/Suspect"],
    tags: "v",
    base: Version::new(3, 3, 1, None),
    folder: "cnf-suspect",
    exe: "suspect-classic.exe",
    about: "its engine Suspect Classic, for NVIDIA cards",
};
/// The last Vodka of its own makers, which Vodka Continued goes on from. It gets no releases any more and is built from
/// its source, which is in Vodka Continued's repository.
pub static VODKA092: Line = Line {
    key: "vodka092",
    base: Version::new(0, 9, 2, None),
    folder: "cnf-vodka092",
    about: "the last Vodka of its own makers, for NVIDIA cards, built from its source",
    ..VODKA
};
/// The Vodka before its last two releases, for who stays on it.
pub static VODKA: Line = Line {
    key: "vodka",
    name: "Vodka",
    repos: &[],
    tags: "v",
    base: Version::new(0, 9, 0, None),
    folder: "cnf-vodka",
    exe: "vodka.exe",
    about: "the Vodka of 22 December 2026, for NVIDIA cards, built from its source",
};
/// The forks whose releases are followed.
pub static LINES: [&Line; 4] = [&VODKAC, &LARPCITY, &SUSPECT, &LEILA];

/// The newest release of each followed fork after the one PlayVice takes by itself, by the fork's key.
pub type Newest = Vec<(&'static str, Release)>;

pub fn newest(root: &Path) -> Newest {
    LINES.iter().filter_map(|l| Some((l.key, l.newest(root)?))).collect()
}

/// The fork whose releases a card follows and the newest one of them in `known`.
pub fn follows<'a>(known: &'a Newest, id: &str) -> Option<(&'static Line, &'a Release)> {
    let fork = line(id)?;
    known.iter().find(|(key, _)| *key == fork.key).map(|(_, r)| (fork, r))
}

/// Whether a card is Leila's.
pub fn is(id: &str) -> bool {
    id == "leila-s" || id == "leila-x"
}

/// The fork a card follows the releases of, if it is such a card.
pub fn line(id: &str) -> Option<&'static Line> {
    LINES.into_iter().find(|l| of(id).is_some_and(|o| o.key == l.key))
}

/// The fork of a card, followed or not.
pub fn of(id: &str) -> Option<&'static Line> {
    let folder = id.strip_suffix("-s").or_else(|| id.strip_suffix("-x"))?;
    [&LEILA, &LARPCITY, &VODKAC, &SUSPECT, &VODKA092, &VODKA].into_iter().find(|l| l.folder == folder)
}

fn newest_of(known: Vec<Release>, base: Version) -> Option<Release> {
    known.into_iter().filter(|r| r.version.is_final() && r.version > base).max_by_key(|r| r.version)
}

impl Line {
    /// Its releases, asked of its repository. A newer one counts once its makers' site lists it as published (the tag comes
    /// first); what an earlier look kept is not asked about again. An error says why there is no answer.
    pub fn check(&self, root: &Path) -> Result<Vec<Release>, String> {
        let known = releases::load_from(&self.file(root));
        let (repo, mut found) = self
            .repos
            .iter()
            .find_map(|repo| Some((repo, releases::check_at(repo, self.tags)?)))
            .ok_or_else(|| format!("{}'s releases could not be read (no network, or its site is down)", self.name))?;
        found.retain(|r| {
            r.version <= self.base
                || !r.version.is_final()
                || known.iter().any(|k| k.tag == r.tag)
                || releases::published(repo, &self.tag(r))
        });
        Ok(found)
    }

    fn file(&self, root: &Path) -> PathBuf {
        root.join("data").join(format!("{}-releases.txt", self.key))
    }

    /// The name its makers gave a release (`vodka-continued-1.1.6`).
    pub fn tag(&self, r: &Release) -> String {
        format!("{}{}", self.tags, r.tag.trim_start_matches('v'))
    }

    /// Keeps what a look found (data/leila-releases.txt, data/vodka-releases.txt). True when something is new.
    pub fn remember(&self, root: &Path, found: &[Release]) -> bool {
        releases::remember_in(&self.file(root), found)
    }

    /// The release the card follows: the newest one after the release PlayVice takes by itself. Release
    /// candidates are passed over.
    pub fn newest(&self, root: &Path) -> Option<Release> {
        newest_of(releases::load_from(&self.file(root)), self.base)
    }

    fn record(&self, root: &Path, key: &str) -> Option<String> {
        let text = std::fs::read_to_string(root.join("layers").join(self.folder).join("BUILD.txt")).ok()?;
        text.lines().find_map(|l| l.strip_prefix(key)?.strip_prefix(':')).map(|v| v.trim().to_string()).filter(|v| !v.is_empty())
    }

    /// The commit of its source the engine in layers/ was built from.
    pub fn built(&self, root: &Path) -> Option<String> {
        self.record(root, "commit")
    }

    /// Whether PlayVice's own build of its engine is here.
    pub fn own(&self, root: &Path) -> bool {
        root.join("layers").join(self.folder).join("bin").join(self.exe).is_file()
    }

    /// Whether a release is not the engine in layers/ yet.
    pub fn due(&self, root: &Path, r: &Release) -> bool {
        self.built(root).as_deref() != Some(r.commit.as_str())
    }

    /// Whether the engine in layers/ is older than the release PlayVice itself names: one an earlier PlayVice put there.
    fn older(&self, root: &Path) -> bool {
        let here = || releases::parse_tag(&format!("v{}", self.recorded(root)?));
        self.own(root) && here().is_some_and(|v| v < self.base)
    }

    /// Whether the next Play brings it up to that release: a download does, a build from source is left to the player.
    pub fn behind(&self, root: &Path) -> bool {
        !self.repos.is_empty() && self.older(root)
    }

    /// The line of the player's answer about a release (offer.rs): its tag and its commit, so that a tag its makers move
    /// is asked about again.
    pub fn offer_key(&self, r: &Release) -> String {
        format!("{} {} {}", self.key, r.tag, r.commit)
    }

    /// Whether a release is fetched on this Play: it is due and the player said yes to it (offer.rs).
    pub fn wanted(&self, root: &Path, r: &Release) -> bool {
        self.due(root, r) && crate::offer::choice(root, &self.offer_key(r)) == Some(true)
    }

    /// Whether a download may take this release: only after the player's yes, for its checksum is its makers' word alone.
    /// Without it PlayVice takes the release sources.txt names, with the checksum kept there.
    pub fn takes(&self, root: &Path, r: &Release) -> bool {
        crate::offer::choice(root, &self.offer_key(r)) == Some(true)
    }

    /// The version the build record names ("fork: Leila 2.2.0").
    fn recorded(&self, root: &Path) -> Option<String> {
        self.record(root, "fork")?.strip_prefix(self.name).map(|v| v.trim().to_string()).filter(|v| !v.is_empty())
    }

    /// The version on the card: the engine that is here, else the one a first Play fetches.
    pub fn version(&self, root: &Path, newest: Option<&Release>) -> String {
        match (self.own(root), self.built(root), newest) {
            // PlayVice's own build: what its record says ("fork: Leila 2.2.0")
            (true, Some(commit), Some(r)) if commit == r.commit => r.version.text(),
            (true, _, _) => self.recorded(root).unwrap_or_else(|| self.base.text()),
            (false, _, Some(r)) if self.takes(root, r) => r.version.text(),
            (false, _, _) => self.base.text(),
        }
    }

    /// The options its settings file has (options/), and whether the engine that starts is the one they are of.
    pub fn options(&self, root: &Path, newest: Option<&Release>) -> Option<crate::larpini::List> {
        let text = crate::larpini::list(self.key)?;
        Some(crate::larpini::List { text, exact: self.version(root, newest) == self.base.text() })
    }

    /// The end of the card's note: what is out, and what the player said to it.
    fn update_note(&self, root: &Path, pending: Option<&Release>) -> String {
        let name = self.name;
        match pending {
            Some(r) => match crate::offer::choice(root, &self.offer_key(r)) {
                Some(true) => format!("; {name} {} is out and comes on the next Play", r.version.text()),
                Some(false) => format!("; {name} {} is out (you skipped it)", r.version.text()),
                None => format!("; {name} {} is out: Play asks whether to update", r.version.text()),
            },
            None if self.behind(root) => format!("; {name} {} comes on the next Play", self.base.text()),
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
pub fn dress(layers: &mut [crate::layers::Layer], root: &Path, installs: &[Install], newest: Option<&Release>) {
    let version = LEILA.version(root, newest);
    let own = LEILA.own(root);
    let pending = newest.filter(|r| (own || home(installs).is_some()) && LEILA.due(root, r));
    let at = match (home(installs), own) {
        (Some(a), true) => format!(
            "started by PlayVice itself, with the pipelines, saves and settings of your Leila install ({})",
            a.root.display()
        ),
        (Some(a), false) => format!(
            "your Leila install, started by PlayVice itself where it stands, with its pipelines, saves and settings ({})",
            a.root.display()
        ),
        (None, true) => "larp with Leila's patches, started by PlayVice itself; its own caches, log and saves".to_string(),
        (None, false) => {
            "larp with Leila's patches, downloaded from its maker on a first Play; its own caches, log and saves".to_string()
        }
    };
    let update = LEILA.update_note(root, pending);
    for l in layers.iter_mut().filter(|l| is(l.id)) {
        let (console, cards) =
            if l.id.ends_with("-s") { ("Series S", "for 6 to 12 GB cards") } else { ("Series X", "for 16 GB cards and more") };
        l.label = leak(format!("Leila {version}, {console}"));
        l.note = leak(format!("{at}{update}; {cards}"));
    }
}

/// The cards of the other forks as this PC has them: the version they are at, and what is out.
pub fn dress_rest(layers: &mut [crate::layers::Layer], root: &Path, newest: &Newest) {
    for l in layers.iter_mut().filter(|l| !is(l.id)) {
        let Some(fork) = of(l.id) else { continue };
        let r = follows(newest, l.id).map(|(_, r)| r);
        let version = fork.version(root, r);
        let update = if line(l.id).is_some() {
            fork.update_note(root, r.filter(|r| fork.own(root) && fork.due(root, r)))
        } else if fork.older(root) {
            // (built from source: an hour's work nobody asked for, so not by itself)
            format!("; for {} {}: Uninstall, then Play", fork.name, fork.base.text())
        } else {
            String::new()
        };
        let console = if l.id.ends_with("-s") { "Series S" } else { "Series X" };
        let cards = if l.id.ends_with("-s") { "for 6 to 12 GB cards" } else { "for 16 GB cards and more" };
        l.label = leak(format!("{} {version}, {console}", fork.name));
        l.note = leak(format!("{}; its own caches, log and saves{update}; {cards}", fork.about));
    }
}

/// Every fork's cards, dressed.
pub fn dress_all(layers: &mut [crate::layers::Layer], root: &Path, installs: &[Install], known: &Newest) {
    dress(layers, root, installs, follows(known, "leila-s").map(|(_, r)| r));
    dress_rest(layers, root, known);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn release(tag: &str, commit: &str) -> Release {
        Release { tag: tag.into(), commit: commit.repeat(40), version: releases::parse_tag(tag).unwrap() }
    }

    #[test]
    fn the_card_follows_the_newest_release_after_the_one_playvice_names() {
        let base = Version::new(2, 1, 0, None);
        assert_eq!(newest_of(vec![release("v1.0.0", "a"), release("v2.0.0", "b"), release("v2.1.0", "c")], base), None);
        let found = vec![release("v2.1.0", "c"), release("v2.2.0", "d"), release("v2.1.1", "e"), release("v2.3.0-rc.1", "f")];
        assert_eq!(newest_of(found.clone(), base).map(|r| r.tag), Some("v2.2.0".to_string()));
        // each fork's own base counts
        assert_eq!(
            newest_of(vec![release("v1.1.5", "a"), release("v1.1.6", "b"), release("v1.2.0-rc.1", "c")], VODKAC.base)
                .map(|r| VODKAC.tag(&r)),
            Some("vodka-continued-1.1.6".to_string())
        );
        assert_eq!(newest_of(vec![release("v1.1.4", "a"), release("v1.1.5", "b")], VODKAC.base), None);
        let key = |id: &str| line(id).map(|l| l.key);
        assert_eq!((key("leila-x"), key("cnf-vodkac-s"), key("cnf-suspect-x")), (Some("leila"), Some("vodkac"), Some("suspect")));
        // the old Vodka is a card of its own, and nobody's releases are followed for it
        assert_eq!((key("cnf-vodka-s"), key("cnf-1-3-1-s"), of("cnf-vodka-s").map(|l| l.key)), (None, None, Some("vodka")));
        assert_eq!((key("cnf-larpcity-s"), key("cnf-131-s")), (Some("larpcity"), None));
    }

    #[test]
    fn the_engine_here_names_the_card_and_an_older_one_is_brought_up() {
        let root = std::env::temp_dir().join(format!("playvice-leila-due-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let layer = root.join("layers").join("leila");
        std::fs::create_dir_all(layer.join("bin")).unwrap();
        let r = release("v9.2.0", "d");
        let record = |version: &str, commit: &str| {
            let text = format!("fork: Leila {version}\naddress: {REPO}\ncommit: {}\n", commit.repeat(40));
            std::fs::write(layer.join("BUILD.txt"), text).unwrap();
        };
        // nothing here yet: a first Play takes the release PlayVice names, and a later one only after a yes
        let base = LEILA.base.text();
        assert_eq!((LEILA.version(&root, None), LEILA.version(&root, Some(&r))), (base.clone(), base.clone()));
        assert!(!LEILA.behind(&root));
        // an engine an earlier PlayVice put there is brought up to the release this one names
        std::fs::write(layer.join("bin").join("leila.exe"), "x").unwrap();
        record("2.1.0", "c");
        assert!(LEILA.behind(&root) && LEILA.due(&root, &r) && LEILA.version(&root, Some(&r)) == "2.1.0");
        assert!(LEILA.update_note(&root, None).contains(&format!("Leila {base} comes on the next Play")));
        record(&base, "c");
        assert!(!LEILA.behind(&root) && LEILA.due(&root, &r));
        record("9.2.0", "d");
        assert!(!LEILA.behind(&root) && !LEILA.due(&root, &r));
        assert_eq!(LEILA.version(&root, Some(&r)), "9.2.0");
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
    fn vodka_continued_follows_its_releases_with_its_own_files() {
        let root = std::env::temp_dir().join(format!("playvice-vodka-due-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let layer = root.join("layers").join("cnf-vodkac");
        std::fs::create_dir_all(layer.join("bin")).unwrap();
        std::fs::write(layer.join("bin").join("vodka-continued.exe"), "x").unwrap();
        std::fs::write(
            layer.join("BUILD.txt"),
            format!("fork: Vodka Continued 1.1.5\naddress: {}\ncommit: {}\n", VODKAC.repos[0], "a".repeat(40)),
        )
        .unwrap();
        let r = release("v1.1.6", "b");
        // a later program is not taken without a yes, not on a first Play either
        assert!(!VODKAC.takes(&root, &r));
        std::fs::rename(&layer, root.join("away")).unwrap();
        assert_eq!(VODKAC.version(&root, Some(&r)), "1.1.5");
        std::fs::rename(root.join("away"), &layer).unwrap();
        assert!(VODKAC.remember(&root, std::slice::from_ref(&r)));
        assert_eq!(VODKAC.newest(&root), Some(r.clone()));
        // Leila's list is another file
        assert_eq!(LEILA.newest(&root), None);
        assert_eq!(
            (VODKAC.version(&root, Some(&r)), VODKAC.due(&root, &r), VODKAC.offer_key(&r)),
            ("1.1.5".to_string(), true, format!("vodkac v1.1.6 {}", r.commit))
        );
        assert!(!VODKAC.wanted(&root, &r));
        crate::offer::choose(&root, &VODKAC.offer_key(&r), true);
        assert!(VODKAC.wanted(&root, &r) && VODKAC.takes(&root, &r));
        let mut cards: Vec<crate::layers::Layer> =
            crate::layers::LAYERS.iter().filter(|l| l.id.starts_with("cnf-vodkac")).cloned().collect();
        dress_rest(&mut cards, &root, &vec![("vodkac", r.clone())]);
        assert_eq!(cards[0].label, "Vodka Continued 1.1.5, Series S");
        assert!(cards[0].note.contains("Vodka Continued 1.1.6 is out and comes on the next Play"));
        std::fs::write(
            layer.join("BUILD.txt"),
            format!("fork: Vodka Continued 1.1.6\naddress: {}\ncommit: {}\n", VODKAC.repos[0], "b".repeat(40)),
        )
        .unwrap();
        assert_eq!((VODKAC.version(&root, Some(&r)), VODKAC.due(&root, &r)), ("1.1.6".to_string(), false));
        let _ = std::fs::remove_dir_all(&root);
    }
}
