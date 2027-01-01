//! larp's releases after the ones PlayVice has cards for: looked for at each start, and offered as a card that is
//! built from its source on a first Play, as the cards PlayVice always has are.
//!
//! larp names its releases with tags: `v1.3.0` is a release, `v1.3.1-rc.4` a release candidate, and each has builds
//! of its own for AMD cards (`v1.3.1-amd-rc.4`), Intel Arc (`-arc`) and Linux / Proton (`v1.3.1-linux-rc.4`). The
//! tags are read with `git ls-remote` (no download, no account) from larp's own site and from its GitHub repository,
//! and what either has counts; a tag of any other form is not a release and is passed over. A tag of a final
//! release counts only once one of the two lists it as a published release: larp's makers set such a tag before the
//! release is out. What was found is kept in data/larp-releases.txt, so a card stays when the PC is offline.
//!
//! A final release is built from its own branch: `release/v1.3.1`, and for the other builds `release/amd-v1.3.1`
//! and `release/linux-v1.3.1`. Since v1.3.1 larp publishes one release for every build under the one tag `v1.3.1`,
//! and the other builds have no tag of their own; a place can also still hold an older tag of that name. So for a
//! final release the branch's head is the commit, a tag of the same release gives way to it, and it counts once
//! `v1.3.1` is a published release. In PlayVice's list such a release has the tag `v1.3.1-linux` or `v1.3.1-amd`.
//!
//! A release found this way is built with the recipe of the release PlayVice was made for (the part larp-release of
//! build-all): larp's makers can change how it is built, and then that build stops with what it could not do.

use std::path::{Path, PathBuf};

use crate::layers::Layer;
use crate::system::{Os, Vendor};

/// Where larp is: its own site (where its releases come out first) and its GitHub repository. A look asks both.
pub const REPOS: [&str; 2] = ["https://git.larpcity.xyz/larpcity/larp", "https://github.com/larpcity/larp"];
/// Where each of them answers whether a tag is a published release (200) or not (404).
const RELEASE_PAGES: [&str; 2] = [
    "https://git.larpcity.xyz/api/v1/repos/larpcity/larp/releases/tags/",
    "https://api.github.com/repos/larpcity/larp/releases/tags/",
];

/// Whose build of a release: larp has one for NVIDIA cards and the rest on Windows, one for AMD cards on Windows
/// and one for Linux / Proton.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Flavor {
    Plain,
    Amd,
    Linux,
}

impl Flavor {
    pub fn of(os: Os, card: Vendor) -> Flavor {
        match (os, card) {
            (Os::Linux, _) => Flavor::Linux,
            (_, Vendor::Amd) => Flavor::Amd,
            _ => Flavor::Plain,
        }
    }
    fn word(self) -> Option<&'static str> {
        match self {
            Flavor::Plain => None,
            Flavor::Amd => Some("amd"),
            Flavor::Linux => Some("linux"),
        }
    }
}

/// A release's number. `rc` is the release candidate's, and for the release itself the highest there is: a release
/// comes after its candidates.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version {
    pub major: u32,
    pub minor: u32,
    pub patch: u32,
    pub rc: u32,
}

const FINAL: u32 = u32::MAX;

impl Version {
    pub const fn new(major: u32, minor: u32, patch: u32, rc: Option<u32>) -> Version {
        Version {
            major,
            minor,
            patch,
            rc: match rc {
                Some(n) => n,
                None => FINAL,
            },
        }
    }
    /// A final release, not a release candidate.
    pub fn is_final(&self) -> bool {
        self.rc == FINAL
    }
    /// "1.3.2", "1.3.2 RC1"
    pub fn text(&self) -> String {
        let number = format!("{}.{}.{}", self.major, self.minor, self.patch);
        if self.rc == FINAL { number } else { format!("{number} RC{}", self.rc) }
    }
    /// Its card's folder in layers/ and data/: "cnf-1-3-2", "cnf-1-3-2-rc-1"
    pub fn folder(&self) -> String {
        let number = format!("cnf-{}-{}-{}", self.major, self.minor, self.patch);
        if self.rc == FINAL { number } else { format!("{number}-rc-{}", self.rc) }
    }
}

/// The newest release PlayVice has a card for by itself, on this system: what comes after it is new. Windows has
/// 1.3.1 RC4 (built from source); Linux has it only in a package that came with the download (layers/cnf-rc), else
/// 1.3.0.
pub fn base(os: Os, root: &Path) -> Version {
    if os == Os::Windows || root.join("layers").join("cnf-rc").is_dir() {
        Version::new(1, 3, 1, Some(4))
    } else {
        Version::new(1, 3, 0, None)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Release {
    pub tag: String,
    /// The commit the tag names (40 hex digits): what is built.
    pub commit: String,
    pub version: Version,
}

/// A tag's release number and whose build it is ("amd", "linux", "arc"; none for the one without a word). None for
/// a tag that is not a release's: `v1.3.1-rc.3-test1`, `v2026.12.05-enhanced`, `v1.2.3-linux.1`.
pub fn parse_tag(tag: &str) -> Option<(Version, Option<&str>)> {
    let mut parts = tag.strip_prefix('v')?.split('-');
    let mut numbers = parts.next()?.split('.').map(|n| {
        if n.len() <= 3 && !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()) { n.parse::<u32>().ok() } else { None }
    });
    let (major, minor, patch) = (numbers.next()??, numbers.next()??, numbers.next()??);
    if numbers.next().is_some() || major >= 100 {
        return None;
    }
    let mut next = parts.next();
    let flavor = next.filter(|w| !w.is_empty() && w.bytes().all(|b| b.is_ascii_lowercase()));
    if flavor.is_some() {
        next = parts.next();
    }
    let rc = match next {
        None => None,
        Some(word) => {
            let n = word.strip_prefix("rc.")?;
            if n.is_empty() || n.len() > 3 || !n.bytes().all(|b| b.is_ascii_digit()) || parts.next().is_some() {
                return None;
            }
            Some(n.parse().ok()?)
        }
    };
    Some((Version::new(major, minor, patch, rc), flavor))
}

/// A final release's own branch (the name after `release/`), for one build: the tag that release has in
/// PlayVice's list and its number. None for a candidate's branch, another build's, or any other name.
pub fn parse_branch(name: &str, flavor: Flavor) -> Option<(String, Version)> {
    let rest = match flavor.word() {
        Some(word) => name.strip_prefix(word)?.strip_prefix('-')?,
        None => name,
    };
    let (version, word) = parse_tag(rest)?;
    let tag = match flavor.word() {
        Some(w) => format!("{rest}-{w}"),
        None => rest.to_string(),
    };
    (word.is_none() && version.is_final()).then_some((tag, version))
}

/// The tag larp publishes a release under, whatever the build: `v1.3.1`.
fn published_as(v: &Version) -> String {
    format!("v{}.{}.{}", v.major, v.minor, v.patch)
}

fn hex40(s: &str) -> bool {
    s.len() == 40 && s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// The releases of one build in what `git ls-remote` printed: `<commit> refs/tags/<tag>` (for a tag with a note of
/// its own the line `<tag>^{}` names the commit, and wins) and, for a final release, `<commit>
/// refs/heads/release/<branch>`, whose commit wins over a tag's.
pub fn parse_remote(text: &str, flavor: Flavor) -> Vec<Release> {
    let mut out: Vec<Release> = Vec::new();
    let mut branches: Vec<String> = Vec::new();
    for line in text.lines() {
        let mut words = line.split_whitespace();
        let (Some(commit), Some(name)) = (words.next(), words.next()) else { continue };
        if !hex40(commit) {
            continue;
        }
        if let Some((tag, version)) = name.strip_prefix("refs/heads/release/").and_then(|b| parse_branch(b, flavor)) {
            match out.iter_mut().find(|r| r.tag == tag) {
                Some(r) => r.commit = commit.to_string(),
                None => out.push(Release { tag: tag.clone(), commit: commit.to_string(), version }),
            }
            branches.push(tag);
            continue;
        }
        let Some(name) = name.strip_prefix("refs/tags/") else { continue };
        let (tag, peeled) = match name.strip_suffix("^{}") {
            Some(tag) => (tag, true),
            None => (name, false),
        };
        let Some((version, word)) = parse_tag(tag) else { continue };
        if word != flavor.word() || branches.iter().any(|b| b == tag) {
            continue;
        }
        match out.iter_mut().find(|r| r.tag == tag) {
            Some(r) if peeled => r.commit = commit.to_string(),
            Some(_) => {}
            None => out.push(Release { tag: tag.to_string(), commit: commit.to_string(), version }),
        }
    }
    out
}

/// larp's releases, asked of both places it is at. `known` are the releases earlier looks kept: a final release
/// among them is not asked about again. An error says why there is no answer (no git on this PC, no network).
pub fn check(flavor: Flavor, known: &[Release]) -> Result<Vec<Release>, String> {
    let answers: Vec<Vec<Release>> = REPOS.iter().filter_map(|repo| check_at(repo, flavor)).collect();
    if answers.is_empty() {
        return Err("larp's releases could not be read (no Git on this PC, or no network)".to_string());
    }
    let mut found = merge(answers);
    found.retain(|r| {
        !r.version.is_final()
            || known.iter().any(|k| k.tag == r.tag)
            || published(&r.tag)
            || (published_as(&r.version) != r.tag && published(&published_as(&r.version)))
    });
    Ok(found)
}

/// What several places answered, as one list: a tag counts once, as the first place that has it names it. (A
/// final release's commit is its branch's head, which both places have alike.)
fn merge(answers: Vec<Vec<Release>>) -> Vec<Release> {
    let mut out: Vec<Release> = Vec::new();
    for r in answers.into_iter().flatten() {
        if !out.iter().any(|o| o.tag == r.tag) {
            out.push(r);
        }
    }
    out
}

/// Whether a tag is a release that is out: one of larp's places lists it as published. Asked with the system's
/// curl (Windows has one since 2018); without an answer the tag is not taken as a release yet.
fn published(tag: &str) -> bool {
    RELEASE_PAGES.iter().any(|page| {
        let mut cmd = std::process::Command::new(if cfg!(windows) { "curl.exe" } else { "curl" });
        cmd.args([
            "-s",
            "-m",
            "15",
            "-o",
            if cfg!(windows) { "NUL" } else { "/dev/null" },
            "-w",
            "%{http_code}",
            &format!("{page}{tag}"),
        ])
        .stdin(std::process::Stdio::null());
        crate::system::output(&mut cmd).is_some_and(|code| code.trim() == "200")
    })
}

/// The releases of a repository: its release tags and its final releases' branches (Leila names its releases as
/// larp does). None without an answer.
pub fn check_at(repo: &str, flavor: Flavor) -> Option<Vec<Release>> {
    let mut cmd = std::process::Command::new(if cfg!(windows) { "git.exe" } else { "git" });
    // no account is asked for, in the terminal or in a window of Git's own: these repositories are public
    cmd.args(["ls-remote", repo, "refs/tags/v*", "refs/heads/release/*"])
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GCM_INTERACTIVE", "never")
        .stdin(std::process::Stdio::null());
    let text = crate::system::output(&mut cmd)?;
    Some(parse_remote(&text, flavor))
}

/// The releases of a repository whose tags begin with another word than larp's `v` (Vodka Continued:
/// `vodka-continued-1.1.5`), as if they were named `v1.1.5`. None without an answer.
pub fn check_tags(repo: &str, prefix: &str) -> Option<Vec<Release>> {
    let mut cmd = std::process::Command::new(if cfg!(windows) { "git.exe" } else { "git" });
    cmd.args(["ls-remote", repo, &format!("refs/tags/{prefix}*")])
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GCM_INTERACTIVE", "never")
        .stdin(std::process::Stdio::null());
    let text = crate::system::output(&mut cmd)?;
    Some(parse_remote(&text.replace(&format!("refs/tags/{prefix}"), "refs/tags/v"), Flavor::Plain))
}

fn file(root: &Path) -> PathBuf {
    root.join("data").join("larp-releases.txt")
}

/// The releases of this PC's build that earlier looks found (data/larp-releases.txt: a tag and its commit a line).
pub fn load(root: &Path, flavor: Flavor) -> Vec<Release> {
    load_from(&file(root), flavor)
}

pub fn load_from(file: &Path, flavor: Flavor) -> Vec<Release> {
    let text = std::fs::read_to_string(file).unwrap_or_default();
    let lines: String = text
        .lines()
        .filter_map(|l| l.split_once(' '))
        .map(|(tag, commit)| format!("{} refs/tags/{}\n", commit.trim(), tag.trim()))
        .collect();
    parse_remote(&lines, flavor)
}

/// Keeps what a look found with what was known: a release PlayVice has shown stays known when larp's repository no
/// longer names it. True when something is new.
pub fn remember(root: &Path, flavor: Flavor, found: &[Release]) -> bool {
    remember_in(&file(root), flavor, found)
}

pub fn remember_in(file: &Path, flavor: Flavor, found: &[Release]) -> bool {
    let mut known = load_from(file, flavor);
    let before = known.clone();
    for r in found {
        match known.iter_mut().find(|k| k.tag == r.tag) {
            Some(k) => k.commit = r.commit.clone(),
            None => known.push(r.clone()),
        }
    }
    if known == before {
        return false;
    }
    // the other builds' lines of the file stay as they are
    let text = std::fs::read_to_string(file).unwrap_or_default();
    let others: Vec<&str> = text
        .lines()
        .filter(|l| l.split_once(' ').and_then(|(tag, _)| parse_tag(tag.trim())).is_some_and(|(_, word)| word != flavor.word()))
        .collect();
    let mut out: String = others.iter().map(|l| format!("{l}\n")).collect();
    out.extend(known.iter().map(|r| format!("{} {}\n", r.tag, r.commit)));
    let _ = file.parent().map(std::fs::create_dir_all).unwrap_or(Ok(())).and_then(|_| std::fs::write(file, out));
    true
}

/// The releases that get a card: after `base`, the newest of them and every one that is built already (a player
/// who built a candidate keeps its card when the next one comes). Newest first.
pub fn shown(known: &[Release], base: Version, built: &dyn Fn(&str) -> bool) -> Vec<Release> {
    let mut new: Vec<Release> = known.iter().filter(|r| r.version > base).cloned().collect();
    new.sort_by(|a, b| b.version.cmp(&a.version));
    new.dedup_by(|a, b| a.version == b.version);
    let newest = new.first().map(|r| r.version);
    new.retain(|r| Some(r.version) == newest || built(&r.version.folder()));
    new
}

/// The release a card is of.
pub fn of<'a>(list: &'a [Release], id: &str) -> Option<&'a Release> {
    list.iter().find(|r| id.strip_prefix(r.version.folder().as_str()).is_some_and(|end| end == "-s" || end == "-x"))
}

fn leak(s: String) -> &'static str {
    Box::leak(s.into_boxed_str())
}

/// The releases' cards: two consoles each, with the program this system and card get.
pub fn cards(list: &[Release], os: Os, card: Vendor) -> Vec<Layer> {
    let exe = match (os, card) {
        (Os::Linux, _) => "larp-linux.exe",
        (_, Vendor::Amd) => "larp-amd.exe",
        _ => "larp.exe",
    };
    let mut out = Vec::new();
    for r in list {
        let folder = r.version.folder();
        let file = leak(format!("{folder}/bin/{exe}"));
        for (end, console, cards) in [("s", "Series S", "for 6 to 12 GB cards"), ("x", "Series X", "for 16 GB cards and more")] {
            let note = format!(
                "new from larp ({}): built from its source on a first Play; starts with your newest save and the pipelines of the build before it; {cards}",
                r.tag
            );
            out.push(Layer {
                id: leak(format!("{folder}-{end}")),
                label: leak(format!("LarpCity {}, {console}", r.version.text())),
                note: leak(note),
                file,
                linux: os == Os::Linux,
                windows: os == Os::Windows,
                made_for: None,
            });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    #[test]
    fn both_places_count_and_a_tag_counts_once() {
        let r = |tag: &str, commit: &str| super::Release {
            tag: tag.to_string(),
            commit: commit.to_string(),
            version: super::parse_tag(tag).unwrap().0,
        };
        let merged =
            super::merge(vec![vec![r("v1.3.1", "a"), r("v1.3.1-rc.4", "b")], vec![r("v1.3.1-rc.4", "x"), r("v1.3.0", "c")]]);
        let tags: Vec<(&str, &str)> = merged.iter().map(|m| (m.tag.as_str(), m.commit.as_str())).collect();
        assert_eq!(tags, [("v1.3.1", "a"), ("v1.3.1-rc.4", "b"), ("v1.3.0", "c")]);
    }

    use super::*;

    const REMOTE: &str = "\
00af3db58c7d00af3db58c7d00af3db58c7d00af\trefs/tags/v1.2.4
15c6efcd5f4e15c6efcd5f4e15c6efcd5f4e15c6\trefs/tags/v1.2.4-amd
f2d29fea48a920b608c2e750d25ebfe06e0288c2\trefs/tags/v1.3.0
68ab8ca4225e43c7211ad1c96bd2a43694b760ef\trefs/tags/v1.3.1-rc.4
2554c234e05ef6e748407c03727e47ebd8eebe6f\trefs/tags/v1.3.1-amd-rc.4
8e011c6809c58e011c6809c58e011c6809c58e01\trefs/tags/v1.3.1-linux-rc.4
d9456f1cd785d9456f1cd785d9456f1cd785d945\trefs/tags/v1.3.1-arc-rc.4
d6d9bdd857dad6d9bdd857dad6d9bdd857dad6d9\trefs/tags/v1.3.1-rc.3-test1
dfb445b015cedfb445b015cedfb445b015cedfb4\trefs/tags/v2026.12.05-enhanced
2de66e0884542de66e0884542de66e0884542de6\trefs/tags/v1.2.3-linux.1
85b5b41a99d785b5b41a99d785b5b41a99d785b5\trefs/tags/v1c2a608-stock-original
1111111111111111111111111111111111111111\trefs/tags/v1.3.1-rc.5
2222222222222222222222222222222222222222\trefs/tags/v1.3.1-rc.5^{}
3333333333333333333333333333333333333333\trefs/tags/v1.3.1
4444444444444444444444444444444444444444\trefs/tags/v1.4.0-rc.1
5555555555555555555555555555555555555555\trefs/heads/main
";

    #[test]
    fn only_a_release_s_tag_is_a_release_and_each_build_has_its_own() {
        assert_eq!(parse_tag("v1.3.0"), Some((Version::new(1, 3, 0, None), None)));
        assert_eq!(parse_tag("v1.3.1-rc.4"), Some((Version::new(1, 3, 1, Some(4)), None)));
        assert_eq!(parse_tag("v1.3.1-amd-rc.4"), Some((Version::new(1, 3, 1, Some(4)), Some("amd"))));
        assert_eq!(parse_tag("v1.2.4-linux"), Some((Version::new(1, 2, 4, None), Some("linux"))));
        for not in [
            "v1.3.1-rc.3-test1",
            "v2026.12.05-enhanced",
            "v2026.12.05",
            "v1.2.3-linux.1",
            "v1c2a608-stock-original",
            "1.3.0",
            "v1.3",
            "v1.3.0-rc.",
            "v1.3.0-rc.x",
            "v1.3.0-",
            "v1.3.0.1",
        ] {
            assert_eq!(parse_tag(not), None, "{not}");
        }
        // a release comes after its candidates, and before the next number's first candidate
        let (rc4, rc5, out, next) = (
            Version::new(1, 3, 1, Some(4)),
            Version::new(1, 3, 1, Some(5)),
            Version::new(1, 3, 1, None),
            Version::new(1, 4, 0, Some(1)),
        );
        assert!(rc4 < rc5 && rc5 < out && out < next && Version::new(1, 3, 0, None) < rc4);
        assert_eq!(
            (out.text(), rc5.text(), out.folder(), rc5.folder()),
            ("1.3.1".to_string(), "1.3.1 RC5".to_string(), "cnf-1-3-1".to_string(), "cnf-1-3-1-rc-5".to_string())
        );

        let plain = parse_remote(REMOTE, Flavor::Plain);
        let tags: Vec<&str> = plain.iter().map(|r| r.tag.as_str()).collect();
        assert_eq!(tags, ["v1.2.4", "v1.3.0", "v1.3.1-rc.4", "v1.3.1-rc.5", "v1.3.1", "v1.4.0-rc.1"]);
        // a tag with a note of its own: the commit it points at
        assert_eq!(plain[3].commit, "2222222222222222222222222222222222222222");
        assert_eq!(
            parse_remote(REMOTE, Flavor::Amd).iter().map(|r| r.tag.as_str()).collect::<Vec<_>>(),
            ["v1.2.4-amd", "v1.3.1-amd-rc.4"]
        );
        assert_eq!(parse_remote(REMOTE, Flavor::Linux).iter().map(|r| r.tag.as_str()).collect::<Vec<_>>(), ["v1.3.1-linux-rc.4"]);
    }

    #[test]
    fn a_final_release_is_its_branch_whatever_a_tag_says() {
        assert_eq!(parse_branch("v1.3.1", Flavor::Plain), Some(("v1.3.1".to_string(), Version::new(1, 3, 1, None))));
        assert_eq!(parse_branch("linux-v1.3.1", Flavor::Linux), Some(("v1.3.1-linux".to_string(), Version::new(1, 3, 1, None))));
        assert_eq!(parse_branch("amd-v1.3.1", Flavor::Amd), Some(("v1.3.1-amd".to_string(), Version::new(1, 3, 1, None))));
        for (not, flavor) in [
            ("linux-v1.3.1", Flavor::Plain),
            ("v1.3.1", Flavor::Linux),
            ("amd-v1.3.1", Flavor::Linux),
            ("linux-v1.2.6-rc.1", Flavor::Linux),
            ("arc-v1.3.1", Flavor::Plain),
            ("v1.3.1-linux", Flavor::Plain),
            ("linux-", Flavor::Linux),
            ("main", Flavor::Plain),
        ] {
            assert_eq!(parse_branch(not, flavor), None, "{not}");
        }
        // what larp's two places said on 11 December 2026, the day v1.3.1 came out: its own site still had an older
        // tag v1.3.1, and the Linux and AMD builds had a branch and no tag
        let site = "\
87f90178aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\trefs/heads/release/amd-v1.3.1
9583b790aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\trefs/heads/release/linux-v1.3.0
616b4395aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\trefs/heads/release/linux-v1.3.1
e6e2350baaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\trefs/heads/release/linux-v1.2.6-rc.1
f2d29feaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\trefs/heads/release/v1.3.0
01a59134aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\trefs/heads/release/v1.3.1
f2d29feaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\trefs/tags/v1.3.0
354ae05caaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\trefs/tags/v1.3.1
68ab8ca4aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\trefs/tags/v1.3.1-rc.4
8e011c68aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\trefs/tags/v1.3.1-linux-rc.4
";
        let short = |list: &[Release]| list.iter().map(|r| format!("{} {}", r.tag, &r.commit[..8])).collect::<Vec<_>>();
        // Windows NVIDIA: the release is the branch's commit, not the older tag's
        assert_eq!(short(&parse_remote(site, Flavor::Plain)), ["v1.3.0 f2d29fea", "v1.3.1 01a59134", "v1.3.1-rc.4 68ab8ca4"]);
        // Linux and AMD: the release is there without a tag
        assert_eq!(
            short(&parse_remote(site, Flavor::Linux)),
            ["v1.3.0-linux 9583b790", "v1.3.1-linux 616b4395", "v1.3.1-linux-rc.4 8e011c68"]
        );
        assert_eq!(short(&parse_remote(site, Flavor::Amd)), ["v1.3.1-amd 87f90178"]);
        // it comes after the candidate, has a card of its own, and is published under the one tag
        let linux = parse_remote(site, Flavor::Linux);
        let new = shown(&linux, Version::new(1, 3, 1, Some(4)), &|_| false);
        assert_eq!(short(&new), ["v1.3.1-linux 616b4395"]);
        assert_eq!((new[0].version.folder(), published_as(&new[0].version)), ("cnf-1-3-1".to_string(), "v1.3.1".to_string()));
        // and it is kept and read back as it was found
        let file = std::env::temp_dir().join(format!("playvice-larp-branch-{}.txt", std::process::id()));
        let _ = std::fs::remove_file(&file);
        assert!(remember_in(&file, Flavor::Linux, &linux));
        assert_eq!(load_from(&file, Flavor::Linux), linux);
        let _ = std::fs::remove_file(&file);
    }

    #[test]
    fn what_is_new_gets_a_card_and_what_was_built_keeps_it() {
        let known = parse_remote(REMOTE, Flavor::Plain);
        let base = Version::new(1, 3, 1, Some(4));
        // the newest only
        let new = shown(&known, base, &|_| false);
        assert_eq!(new.iter().map(|r| r.tag.as_str()).collect::<Vec<_>>(), ["v1.4.0-rc.1"]);
        // and the candidate the player built before it came
        let new = shown(&known, base, &|folder| folder == "cnf-1-3-1-rc-5");
        assert_eq!(new.iter().map(|r| r.tag.as_str()).collect::<Vec<_>>(), ["v1.4.0-rc.1", "v1.3.1-rc.5"]);
        // nothing after what PlayVice has: no card
        assert!(shown(&parse_remote(REMOTE, Flavor::Amd), base, &|_| true).is_empty());

        let cards = cards(&new, Os::Windows, Vendor::Amd);
        assert_eq!(
            cards.iter().map(|c| c.id).collect::<Vec<_>>(),
            ["cnf-1-4-0-rc-1-s", "cnf-1-4-0-rc-1-x", "cnf-1-3-1-rc-5-s", "cnf-1-3-1-rc-5-x"]
        );
        assert_eq!(
            (cards[0].label, cards[0].file, cards[0].windows, cards[0].linux),
            ("LarpCity 1.4.0 RC1, Series S", "cnf-1-4-0-rc-1/bin/larp-amd.exe", true, false)
        );
        assert_eq!(super::cards(&new, Os::Linux, Vendor::Nvidia)[0].file, "cnf-1-4-0-rc-1/bin/larp-linux.exe");
        assert_eq!(of(&new, "cnf-1-3-1-rc-5-x").map(|r| r.tag.as_str()), Some("v1.3.1-rc.5"));
        assert_eq!(of(&new, "cnf-131-x"), None);
        assert!(crate::layers::larp_like(cards[0].id));
    }

    #[test]
    fn what_a_look_found_is_kept_for_the_next_start() {
        let root = std::env::temp_dir().join(format!("playvice-larp-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        assert!(load(&root, Flavor::Plain).is_empty());
        assert!(remember(&root, Flavor::Plain, &parse_remote(REMOTE, Flavor::Plain)));
        assert!(remember(&root, Flavor::Linux, &parse_remote(REMOTE, Flavor::Linux)));
        // the same again is nothing new; each build reads its own
        assert!(!remember(&root, Flavor::Plain, &parse_remote(REMOTE, Flavor::Plain)));
        assert_eq!(load(&root, Flavor::Plain), parse_remote(REMOTE, Flavor::Plain));
        assert_eq!(load(&root, Flavor::Linux).len(), 1);
        // a release larp's repository no longer names stays known
        assert!(!remember(&root, Flavor::Plain, &[]));
        assert_eq!(load(&root, Flavor::Plain).len(), 6);
        // a file somebody wrote nonsense into gives no card
        std::fs::write(file(&root), "v9.9.9 not-a-commit\nrm -rf / 0000000000000000000000000000000000000000\n").unwrap();
        assert!(load(&root, Flavor::Plain).is_empty());
        // the base: Windows has 1.3.1 RC4, Linux only with the downloaded package
        assert_eq!(base(Os::Windows, &root), Version::new(1, 3, 1, Some(4)));
        assert_eq!(base(Os::Linux, &root), Version::new(1, 3, 0, None));
        std::fs::create_dir_all(root.join("layers").join("cnf-rc")).unwrap();
        assert_eq!(base(Os::Linux, &root), Version::new(1, 3, 1, Some(4)));
        let _ = std::fs::remove_dir_all(&root);
    }
}
