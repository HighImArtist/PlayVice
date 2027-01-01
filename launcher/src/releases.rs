//! The releases of the forks whose cards follow them (leila.rs): read from their repositories at each start, without an
//! account.
//!
//! They name a release with a tag: `v1.4.3` (LarpCity, Leila, Suspect) or `vodka-continued-1.1.5`, which is read here as
//! `v1.1.5`. A tag with a word behind the number (`v1.3.1-amd-rc.4`, `v2026.12.05-enhanced`) is another build's or none
//! at all, and is passed over. What was found is kept in data/<fork>-releases.txt, a tag and its commit a line.

use std::path::Path;
use std::process::{Command, Stdio};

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
        if self.is_final() { number } else { format!("{number} RC{}", self.rc) }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Release {
    pub tag: String,
    /// The commit the tag names (40 hex digits).
    pub commit: String,
    pub version: Version,
}

/// The number of a release's tag: `v1.3.0`, `v1.3.1-rc.4`. None for any other tag.
pub fn parse_tag(tag: &str) -> Option<Version> {
    let (number, rc) = match tag.strip_prefix('v')?.split_once("-rc.") {
        Some((number, rc)) => (number, Some(rc)),
        None => (tag.strip_prefix('v')?, None),
    };
    let digits =
        |s: &str| ((1..=3).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_digit())).then(|| s.parse::<u32>().ok()).flatten();
    let parts = number.split('.').map(digits).collect::<Option<Vec<u32>>>()?;
    let &[major, minor, patch] = parts.as_slice() else { return None };
    let rc = match rc {
        Some(rc) => Some(digits(rc)?),
        None => None,
    };
    Some(Version::new(major, minor, patch, rc))
}

fn hex40(s: &str) -> bool {
    s.len() == 40 && s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// The releases in a list of a repository's names: `<commit> refs/tags/<tag>` a line (for a tag with a note of its own the
/// line `<tag>^{}` names the commit, and wins). `prefix` is what the repository's release tags begin with. A line as the
/// repository sends it itself has four digits for its length in front of the commit.
pub fn parse_remote(text: &str, prefix: &str) -> Vec<Release> {
    let mut out: Vec<Release> = Vec::new();
    for line in text.lines() {
        let mut words = line.split_whitespace();
        let (Some(commit), Some(name)) = (words.next(), words.next()) else { continue };
        let commit = if commit.len() == 44 { commit.get(4..).unwrap_or_default() } else { commit };
        let Some(name) = name.strip_prefix("refs/tags/").filter(|_| hex40(commit)) else { continue };
        let (name, peeled) = match name.strip_suffix("^{}") {
            Some(name) => (name, true),
            None => (name, false),
        };
        let Some(tag) = name.strip_prefix(prefix).map(|number| format!("v{number}")) else { continue };
        let Some(version) = parse_tag(&tag) else { continue };
        match out.iter_mut().find(|r| r.tag == tag) {
            Some(r) if peeled => r.commit = commit.to_string(),
            Some(_) => {}
            None => out.push(Release { tag, commit: commit.to_string(), version }),
        }
    }
    out
}

/// Windows has a curl of its own since 2018.
fn curl() -> Command {
    let mut cmd = Command::new(if cfg!(windows) { "curl.exe" } else { "curl" });
    cmd.args(["-sSL", "--proto", "=https", "--proto-redir", "=https", "-m", "20"]).stdin(Stdio::null());
    cmd
}

/// The releases of a repository. Asked with Git where it is there, else over the web as Git itself asks. None without an
/// answer.
pub fn check_at(repo: &str, prefix: &str) -> Option<Vec<Release>> {
    let mut git = Command::new(if cfg!(windows) { "git.exe" } else { "git" });
    // no account is asked for, in the terminal or in a window of Git's own: these repositories are public
    git.args(["ls-remote", repo, &format!("refs/tags/{prefix}*")])
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_ASKPASS", "")
        .env("GCM_INTERACTIVE", "never")
        .stdin(Stdio::null());
    let text = crate::system::output(&mut git).filter(|t| !t.trim().is_empty()).or_else(|| {
        crate::system::output(curl().args(["-f", &format!("{repo}/info/refs?service=git-upload-pack")]))
            .filter(|t| t.contains("refs/"))
    })?;
    Some(parse_remote(&text, prefix))
}

/// Where a repository's site says whether a tag is a published release.
fn page(repo: &str, tag: &str) -> Option<String> {
    let (host, path) = repo.strip_prefix("https://")?.split_once('/')?;
    Some(match host {
        "github.com" => format!("https://api.github.com/repos/{path}/releases/tags/{tag}"),
        _ => format!("https://{host}/api/v1/repos/{path}/releases/tags/{tag}"),
    })
}

/// Whether a tag is a release that is out: makers set the tag first. Without an answer it is not taken as one yet.
pub fn published(repo: &str, tag: &str) -> bool {
    let nowhere = if cfg!(windows) { "NUL" } else { "/dev/null" };
    page(repo, tag).is_some_and(|at| {
        crate::system::output(curl().args(["-o", nowhere, "-w", "%{http_code}", &at])).is_some_and(|code| code.trim() == "200")
    })
}

/// The releases earlier looks found.
pub fn load_from(file: &Path) -> Vec<Release> {
    let text = std::fs::read_to_string(file).unwrap_or_default();
    let lines: String = text
        .lines()
        .filter_map(|l| l.split_once(' '))
        .map(|(tag, commit)| format!("{} refs/tags/{}\n", commit.trim(), tag.trim()))
        .collect();
    parse_remote(&lines, "v")
}

/// Keeps what a look found with what was known: a release stays known when its repository no longer names it. True when
/// something is new.
pub fn remember_in(file: &Path, found: &[Release]) -> bool {
    let mut known = load_from(file);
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
    let out: String = known.iter().map(|r| format!("{} {}\n", r.tag, r.commit)).collect();
    let _ = file.parent().map(std::fs::create_dir_all).unwrap_or(Ok(())).and_then(|_| std::fs::write(file, out));
    true
}

/// The data folders LarpCity's cards had before there was one card for its newest release, the newest first:
/// `cnf-1-3-1`, `cnf-1-3-1-rc-5`, and the cards PlayVice had itself. The card starts as a copy of the first that is there.
pub fn older_larpcity(root: &Path) -> Vec<String> {
    let number = |folder: &str| {
        let rest = folder.strip_prefix("cnf-")?;
        let (number, rc) = match rest.split_once("-rc-") {
            Some((number, rc)) => (number, format!("-rc.{rc}")),
            None => (rest, String::new()),
        };
        parse_tag(&format!("v{}{rc}", number.replace('-', ".")))
    };
    let folders = std::fs::read_dir(root.join("data")).into_iter().flatten().flatten();
    let mut found: Vec<(Version, String)> = folders
        .filter(|e| e.path().is_dir())
        .filter_map(|e| e.file_name().into_string().ok())
        .filter_map(|f| Some((number(&f)?, f)))
        .collect();
    found.sort();
    let found = found.into_iter().rev().map(|(_, f)| f);
    found.chain(["cnf-rc", "cnf-131", "cnf-130"].map(str::to_string)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const REMOTE: &str = "\
15c6efcd5f4e15c6efcd5f4e15c6efcd5f4e15c6\trefs/tags/v1.2.4-amd
f2d29fea48a920b608c2e750d25ebfe06e0288c2\trefs/tags/v1.3.0
68ab8ca4225e43c7211ad1c96bd2a43694b760ef\trefs/tags/v1.3.1-rc.4
d9456f1cd785d9456f1cd785d9456f1cd785d945\trefs/tags/v1.3.1-arc-rc.4
1111111111111111111111111111111111111111\trefs/tags/v1.3.1-rc.5
2222222222222222222222222222222222222222\trefs/tags/v1.3.1-rc.5^{}
5555555555555555555555555555555555555555\trefs/heads/main
";

    #[test]
    fn only_a_release_s_tag_is_a_release() {
        assert_eq!(parse_tag("v1.4.3"), Some(Version::new(1, 4, 3, None)));
        assert_eq!(parse_tag("v1.3.1-rc.4"), Some(Version::new(1, 3, 1, Some(4))));
        for not in [
            "v1.3.1-amd-rc.4",
            "v1.2.4-linux",
            "v1.3.1-rc.3-test1",
            "v2026.12.05-enhanced",
            "v2026.12.05",
            "v1.2.3-linux.1",
            "v1c2a608-stock-original",
            "v1.4-rc.4",
            "1.3.0",
            "v1.3",
            "v1.3.0-rc.",
            "v1.3.0-rc.x",
            "v1.3.0-",
            "v1.3.0.1",
            "v+1.3.0",
        ] {
            assert_eq!(parse_tag(not), None, "{not}");
        }
        // a release comes after its candidates, and before the next number's first candidate
        let (rc4, out, next) = (Version::new(1, 3, 1, Some(4)), Version::new(1, 3, 1, None), Version::new(1, 4, 0, Some(1)));
        assert!(rc4 < out && out < next && out.is_final() && !rc4.is_final());
        assert_eq!((out.text(), rc4.text()), ("1.3.1".to_string(), "1.3.1 RC4".to_string()));
    }

    #[test]
    fn a_repository_s_answer_is_read_either_way() {
        let found = parse_remote(REMOTE, "v");
        assert_eq!(found.iter().map(|r| r.tag.as_str()).collect::<Vec<_>>(), ["v1.3.0", "v1.3.1-rc.4", "v1.3.1-rc.5"]);
        // a tag with a note of its own: the commit it points at
        assert_eq!(found[2].commit, "2".repeat(40));
        // as the repository sends it over the web: a length before each line
        let (a, b) = ("a".repeat(40), "b".repeat(40));
        let web = format!(
            "001e# service=git-upload-pack\n0000015c{a} HEAD\0multi_ack\n003f{a} refs/heads/main\n004d{b} refs/tags/vodka-continued-1.1.6\n0050{a} refs/tags/vodka-continued-1.1.6^{{}}\n0054{b} refs/tags/vodka-continued-1.1.6-beta.1\n0000"
        );
        let found = parse_remote(&web, "vodka-continued-");
        assert_eq!(found, [Release { tag: "v1.1.6".into(), commit: a, version: Version::new(1, 1, 6, None) }]);
    }

    #[test]
    fn a_release_s_page_is_its_site_s() {
        assert_eq!(
            page("https://github.com/tshadofr/Leila", "v2.5.1").as_deref(),
            Some("https://api.github.com/repos/tshadofr/Leila/releases/tags/v2.5.1")
        );
        assert_eq!(
            page("https://git.larpcity.xyz/larpcity/larp", "v1.4.3").as_deref(),
            Some("https://git.larpcity.xyz/api/v1/repos/larpcity/larp/releases/tags/v1.4.3")
        );
    }

    #[test]
    fn what_a_look_found_is_kept_for_the_next_start() {
        let root = std::env::temp_dir().join(format!("playvice-releases-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let file = root.join("data/x-releases.txt");
        assert!(load_from(&file).is_empty());
        assert!(remember_in(&file, &parse_remote(REMOTE, "v")));
        assert!(!remember_in(&file, &parse_remote(REMOTE, "v")) && !remember_in(&file, &[]));
        assert_eq!(load_from(&file), parse_remote(REMOTE, "v"));
        // a file somebody wrote nonsense into gives no release
        std::fs::write(&file, "v9.9.9 not-a-commit\nrm -rf / 0000000000000000000000000000000000000000\n").unwrap();
        assert!(load_from(&file).is_empty());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn larpcity_s_older_folders_come_newest_first() {
        let root = std::env::temp_dir().join(format!("playvice-older-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        for d in ["cnf-1-3-1-rc-5", "cnf-1-3-1", "cnf-1-3-1-s", "cnf-130", "cnf-1-4-0", "cnf-vodka", "cnf-larpcity", "leila"] {
            std::fs::create_dir_all(root.join("data").join(d)).unwrap();
        }
        assert_eq!(older_larpcity(&root), ["cnf-1-4-0", "cnf-1-3-1", "cnf-1-3-1-rc-5", "cnf-rc", "cnf-131", "cnf-130"]);
        let _ = std::fs::remove_dir_all(&root);
    }
}
