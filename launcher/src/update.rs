//! PlayVice keeps itself up to date. At an update address (a folder, or an https address) lies `latest.txt`:
//!
//! ```text
//! version=1.0.1
//! linux=PlayVice <sha256 of the file>
//! windows=PlayVice.exe <sha256 of the file>
//! ```
//!
//! with the programs it names beside it (launcher/make-update.sh writes such a folder). A start looks there; a
//! newer program is fetched, checked against its checksum and put in this one's place, which is kept beside it as
//! `<name>.old` until the next start. The running program stays what it is: the new one runs from the next start.
//! The build scripts travel inside the program (embed.rs), so they are updated with it.
//! The address is `update=` of data/play.cfg (`off` for none), else the one the program was built with
//! (PLAY_UPDATE_URL), else there is none and nothing is looked up.
//!
//! A third kind of address is a branch of a git repository, `git+https://host/owner/repo.git#branch`, with the same
//! files at its top. A repository on GitHub is asked over https first (raw.githubusercontent.com has a public
//! repository's files), so a PC without git gets its updates too. Its files are read at the branch's newest commit
//! (api.github.com names it): by the branch's name GitHub gives files of up to five minutes ago, each file with an
//! age of its own, so that a new latest.txt can come with the old program. Where that gives nothing (a private repository,
//! another host) the branch is fetched with the PC's own git, so a private repository works for whoever may read
//! it: git asks for the sign-in once (on Windows its own sign-in window) and keeps it.

use std::path::{Path, PathBuf};
use std::process::Command;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Where updates come from, if anywhere: an absolute folder or an https address, without a slash at its end.
pub fn source(cfg: Option<&str>) -> Option<String> {
    let s = cfg
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .or(option_env!("PLAY_UPDATE_URL"))
        .map(|s| s.trim().trim_end_matches('/').to_string())?;
    (s != "off" && (s.starts_with("https://") || s.starts_with("git+https://") || Path::new(&s).is_absolute())).then_some(s)
}

#[derive(Debug, PartialEq)]
pub struct Latest {
    pub version: String,
    pub file: String,
    pub sha256: String,
}

fn numbers(v: &str) -> Option<Vec<u64>> {
    v.trim().split('.').map(|p| p.parse().ok()).collect()
}

/// Whether version `theirs` is past `ours` (numbers with dots between them).
pub fn newer(theirs: &str, ours: &str) -> bool {
    matches!((numbers(theirs), numbers(ours)), (Some(a), Some(b)) if a > b)
}

/// What latest.txt offers for `system` ("linux", "windows"). None for a file that is not one, and for a program
/// name that is anything but a plain file name.
pub fn parse(text: &str, system: &str) -> Option<Latest> {
    let get =
        |k: &str| text.lines().filter_map(|l| l.split_once('=')).find(|(a, _)| a.trim() == k).map(|(_, v)| v.trim().to_string());
    let version = get("version")?;
    let line = get(system)?;
    let (file, sum) = line.split_once(char::is_whitespace)?;
    let (file, sum) = (file.trim(), sum.trim().to_ascii_lowercase());
    let plain =
        !file.is_empty() && !file.starts_with('.') && file.chars().all(|c| c.is_ascii_alphanumeric() || "._-".contains(c));
    let hex = sum.len() == 64 && sum.chars().all(|c| c.is_ascii_hexdigit());
    (plain && hex && numbers(&version).is_some()).then(|| Latest { version, file: file.to_string(), sha256: sum })
}

/// git, without a console window on Windows and without questions in a terminal nobody sees (its sign-in window
/// may still come).
fn git(dir: &Path) -> Command {
    let mut cmd = Command::new(if cfg!(windows) { "git.exe" } else { "git" });
    cmd.arg("-C").arg(dir).env("GIT_TERMINAL_PROMPT", "0").stdin(std::process::Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    cmd
}

/// A git address or a branch's name with nothing in it that a command line reads as its own.
fn plain(s: &str) -> bool {
    !s.is_empty() && !s.starts_with('-') && s.chars().all(|c| c.is_ascii_alphanumeric() || "._-/:@".contains(c))
}

/// The https address of the files of `branch` in a repository on GitHub (`https://github.com/owner/repo.git`):
/// GitHub gives a public repository's files there, without git and without a sign-in. None for another host.
pub fn github_raw(url: &str, branch: &str) -> Option<String> {
    if !plain(url) || !plain(branch) {
        return None;
    }
    let path = url.strip_prefix("https://github.com/")?.trim_end_matches('/');
    let path = path.strip_suffix(".git").unwrap_or(path);
    let (owner, repo) = path.split_once('/')?;
    (!owner.is_empty() && !repo.is_empty() && !repo.contains('/'))
        .then(|| format!("https://raw.githubusercontent.com/{owner}/{repo}/{branch}"))
}

/// Where GitHub names the newest commit of `branch`.
fn github_tip(url: &str, branch: &str) -> Option<String> {
    let raw = github_raw(url, branch)?;
    let path = raw.strip_prefix("https://raw.githubusercontent.com/")?.strip_suffix(branch)?;
    Some(format!("https://api.github.com/repos/{path}commits/{branch}"))
}

/// A commit's name, if `text` is one.
fn commit(text: &str) -> Option<&str> {
    Some(text.trim()).filter(|t| t.len() == 40 && t.chars().all(|c| c.is_ascii_hexdigit()))
}

/// The https address of the files of `branch` at its newest commit, where GitHub says which one that is; else by the
/// branch's name.
fn github_files(url: &str, branch: &str) -> Option<String> {
    let raw = github_raw(url, branch)?;
    let mut cmd = Command::new(if cfg!(windows) { "curl.exe" } else { "curl" });
    cmd.args(["-fsSL", "--proto", "=https", "--proto-redir", "=https", "--connect-timeout", "10", "--max-time", "20"])
        .args(["-H", "Accept: application/vnd.github.sha"])
        .arg(github_tip(url, branch)?);
    let said = crate::system::output(&mut cmd).unwrap_or_default();
    commit(&said).and_then(|c| github_raw(url, c)).or(Some(raw))
}

/// The newest commit of `branch` at the git address `url`, fetched (without its history) into the folder `cache`,
/// which then stands for the update address: its files are read with [`fetch`] as `git:<cache>`.
fn fetch_branch(url: &str, branch: &str, cache: &Path) -> Result<String, String> {
    if !plain(url) || !plain(branch) {
        return Err(format!("not a git address and branch: {url} {branch}"));
    }
    std::fs::create_dir_all(cache).map_err(|e| format!("{}: {e}", cache.display()))?;
    if !cache.join("HEAD").is_file() {
        let made = git(cache).args(["init", "-q", "--bare"]).status();
        if !made.is_ok_and(|s| s.success()) {
            return Err("git is not on this PC, or could not make its folder".into());
        }
    }
    let got =
        git(cache).args(["fetch", "-q", "--depth", "1", "--no-tags", url, branch]).stderr(std::process::Stdio::null()).status();
    if !got.is_ok_and(|s| s.success()) {
        return Err(format!("could not fetch {branch} of {url} (no connection, or no sign-in that may read it)"));
    }
    Ok(format!("git:{}", cache.display()))
}

/// One file of the update address, written to `to`.
fn fetch(source: &str, name: &str, to: &Path) -> Result<(), String> {
    if let Some(cache) = source.strip_prefix("git:") {
        // a file of the commit fetch_branch fetched
        let out = std::fs::File::create(to).map_err(|e| format!("{}: {e}", to.display()))?;
        let ok = git(Path::new(cache))
            .args(["cat-file", "blob", &format!("FETCH_HEAD:{name}")])
            .stdout(out)
            .stderr(std::process::Stdio::null())
            .status();
        if ok.is_ok_and(|s| s.success()) { Ok(()) } else { Err(format!("{name} is not in the update branch")) }
    } else if source.starts_with("https://") {
        let url = format!("{source}/{name}");
        let mut cmd = Command::new(if cfg!(windows) { "curl.exe" } else { "curl" });
        cmd.args(["-fsSL", "--proto", "=https", "--proto-redir", "=https", "--connect-timeout", "10", "--max-time", "300", "-o"])
            .arg(to)
            .arg(&url);
        crate::system::output(&mut cmd).map(|_| ()).ok_or_else(|| format!("could not fetch {url}"))
    } else {
        let from = Path::new(source).join(name);
        std::fs::copy(&from, to).map(|_| ()).map_err(|e| format!("{}: {e}", from.display()))
    }
}

fn beside(exe: &Path, end: &str) -> Option<PathBuf> {
    let name = exe.file_name()?.to_str()?;
    Some(exe.with_file_name(format!("{name}.{end}")))
}

/// Removes what an earlier update left beside the program.
pub fn clean(exe: &Path) {
    for end in ["old", "new", "latest"] {
        if let Some(f) = beside(exe, end) {
            let _ = std::fs::remove_file(f);
        }
    }
}

/// Looks at the update address and, when it has a newer PlayVice, puts that in the place of `exe`. Gives the
/// version that was put there, or None when this one is the newest.
pub fn run(source: &str, exe: &Path, scratch: &Path) -> Result<Option<String>, String> {
    let Some(address) = source.strip_prefix("git+") else {
        return from(source, exe);
    };
    let (url, branch) = address.split_once('#').ok_or("the git update address names no branch (address#branch)")?;
    // a repository on GitHub: over https first, which needs no git on this PC
    let https = match github_files(url, branch) {
        Some(raw) => match from(&raw, exe) {
            Ok(done) => return Ok(done),
            Err(e) => e,
        },
        None => "not a repository on GitHub".to_string(),
    };
    // else with git: the branch is fetched into `scratch` first (a folder in PlayVice's own, so that nothing of it
    // lands on another drive than the player chose)
    let fetched =
        fetch_branch(url, branch, &scratch.join("playvice-update.git")).map_err(|e| format!("{e}; over https: {https}"))?;
    from(&fetched, exe)
}

/// [`run`] for an address whose files are read as they lie there: a folder, an https address, or `git:<cache>`.
fn from(source: &str, exe: &Path) -> Result<Option<String>, String> {
    let part = |end: &str| beside(exe, end).ok_or_else(|| format!("{}: not a program's place", exe.display()));
    let (list, new, old) = (part("latest")?, part("new")?, part("old")?);
    let fetched = fetch(source, "latest.txt", &list);
    let text = std::fs::read_to_string(&list).unwrap_or_default();
    let _ = std::fs::remove_file(&list);
    fetched?;
    let latest =
        parse(&text, if cfg!(windows) { "windows" } else { "linux" }).ok_or("latest.txt names no program for this system")?;
    if !newer(&latest.version, VERSION) {
        return Ok(None);
    }
    let checked = fetch(source, &latest.file, &new).and_then(|()| {
        let bytes = std::fs::read(&new).map_err(|e| format!("{}: {e}", new.display()))?;
        if sha256(&bytes) == latest.sha256 {
            Ok(())
        } else {
            Err(format!("{} is not the file latest.txt names (its checksum differs)", latest.file))
        }
    });
    if let Err(e) = checked {
        let _ = std::fs::remove_file(&new);
        return Err(e);
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&new, std::fs::Permissions::from_mode(0o755));
    }
    // a running program can be renamed on both systems, not overwritten
    let _ = std::fs::remove_file(&old);
    std::fs::rename(exe, &old).map_err(|e| format!("{}: {e}", exe.display()))?;
    if let Err(e) = std::fs::rename(&new, exe) {
        let _ = std::fs::rename(&old, exe);
        let _ = std::fs::remove_file(&new);
        return Err(format!("{}: {e}", exe.display()));
    }
    Ok(Some(latest.version))
}

/// SHA-256 of `data`, as 64 hex digits.
pub fn sha256(data: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5, 0xd807aa98, 0x12835b01,
        0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc,
        0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147,
        0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
        0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116, 0x1e376c08,
        0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3, 0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208,
        0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
    ];
    let mut h: [u32; 8] = [0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19];
    let mut msg = data.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend((data.len() as u64 * 8).to_be_bytes());
    for block in msg.chunks(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([block[4 * i], block[4 * i + 1], block[4 * i + 2], block[4 * i + 3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let mut v = h;
        for i in 0..64 {
            let s1 = v[4].rotate_right(6) ^ v[4].rotate_right(11) ^ v[4].rotate_right(25);
            let ch = (v[4] & v[5]) ^ (!v[4] & v[6]);
            let t1 = v[7].wrapping_add(s1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]);
            let s0 = v[0].rotate_right(2) ^ v[0].rotate_right(13) ^ v[0].rotate_right(22);
            let maj = (v[0] & v[1]) ^ (v[0] & v[2]) ^ (v[1] & v[2]);
            v = [t1.wrapping_add(s0.wrapping_add(maj)), v[0], v[1], v[2], v[3].wrapping_add(t1), v[4], v[5], v[6]];
        }
        for (x, y) in h.iter_mut().zip(v) {
            *x = x.wrapping_add(y);
        }
    }
    h.iter().map(|x| format!("{x:08x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn source_of(text: &str) -> Option<String> {
        source(Some(text))
    }

    #[test]
    fn the_checksum_is_sha_256() {
        assert_eq!(sha256(b""), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
        assert_eq!(sha256(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        assert_eq!(sha256(&[b'a'; 1000]), "41edece42d63e8d9bf515a9ba6932e1c20cbc9f5a5d134645adb5db1b9737ea3");
    }

    #[test]
    fn a_branch_on_github_has_an_https_address() {
        let raw = Some("https://raw.githubusercontent.com/someone/repo/updates".to_string());
        assert_eq!(github_raw("https://github.com/someone/repo.git", "updates"), raw);
        assert_eq!(github_raw("https://github.com/someone/repo/", "updates"), raw);
        assert_eq!(
            github_raw("https://github.com/someone/repo.git", "line/updates"),
            Some("https://raw.githubusercontent.com/someone/repo/line/updates".to_string())
        );
        // another host, half an address, a word a command line would read as its own
        assert_eq!(github_raw("https://git.example.org/someone/repo.git", "updates"), None);
        assert_eq!(github_raw("https://github.com/someone", "updates"), None);
        assert_eq!(github_raw("https://github.com/someone/repo/more", "updates"), None);
        assert_eq!(github_raw("https://github.com/someone/repo.git", "-o"), None);
        assert_eq!(github_raw("https://github.com/someone/repo.git", "a b"), None);
        // where its newest commit is asked, and what counts as an answer
        let tip = |branch| github_tip("https://github.com/someone/repo.git", branch);
        assert_eq!(tip("updates").unwrap(), "https://api.github.com/repos/someone/repo/commits/updates");
        assert_eq!(tip("line/updates").unwrap(), "https://api.github.com/repos/someone/repo/commits/line/updates");
        assert_eq!(github_tip("https://git.example.org/someone/repo.git", "updates"), None);
        let sha = "3d92e2a217a7f8bff7230b79100a62e3fac32949";
        assert_eq!((commit(&format!("{sha}\n")), commit("{\"message\":\"rate limit\"}"), commit("")), (Some(sha), None, None));
    }

    #[test]
    fn a_version_is_newer_by_its_numbers() {
        assert!(newer("1.0.1", "1.0.0") && newer("1.10.0", "1.9.9") && newer("2.0", "1.9.9"));
        assert!(!newer("1.0.0", "1.0.0") && !newer("0.9.9", "1.0.0") && !newer("new", "1.0.0"));
    }

    #[test]
    fn latest_txt_names_a_plain_file_and_its_checksum() {
        let sum = "a".repeat(64);
        let text = format!("version=1.2.0\r\nlinux=PlayVice {sum}\r\nwindows=PlayVice.exe {}\r\n", sum.to_uppercase());
        assert_eq!(
            parse(&text, "windows"),
            Some(Latest { version: "1.2.0".into(), file: "PlayVice.exe".into(), sha256: sum.clone() })
        );
        assert_eq!(parse(&text, "linux").unwrap().file, "PlayVice");
        assert_eq!(parse(&format!("version=1.2.0\nlinux=../PlayVice {sum}\n"), "linux"), None);
        assert_eq!(parse(&format!("version=1.2.0\nlinux=PlayVice {}\n", &sum[1..]), "linux"), None);
        assert_eq!(parse("<html>not found</html>", "linux"), None);
    }

    #[test]
    fn an_update_comes_from_a_branch_of_a_git_repository() {
        if crate::system::which("git").is_none() {
            return;
        }
        let dir = std::env::temp_dir().join(format!("playvice-update-git-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let (repo, at) = (dir.join("repo"), dir.join("at"));
        std::fs::create_dir_all(&repo).unwrap();
        std::fs::create_dir_all(&at).unwrap();
        let name = if cfg!(windows) { "windows" } else { "linux" };
        std::fs::write(repo.join("PlayVice-new"), "new program").unwrap();
        std::fs::write(repo.join("latest.txt"), format!("version=9999.0.0\n{name}=PlayVice-new {}\n", sha256(b"new program")))
            .unwrap();
        let g = |args: &[&str]| {
            assert!(
                git(&repo)
                    .args(["-c", "user.name=t", "-c", "user.email=t@t", "-c", "commit.gpgsign=false"])
                    .args(args)
                    .status()
                    .unwrap()
                    .success(),
                "{args:?}"
            )
        };
        g(&["init", "-q"]);
        g(&["checkout", "-q", "-b", "updates"]);
        g(&["add", "-A"]);
        g(&["commit", "-q", "-m", "update"]);
        let exe = at.join("PlayVice");
        std::fs::write(&exe, "old program").unwrap();
        let cache = dir.join("cache.git");
        let source = fetch_branch(&repo.display().to_string(), "updates", &cache).unwrap();
        assert_eq!(run(&source, &exe, &dir), Ok(Some("9999.0.0".to_string())));
        assert_eq!(std::fs::read_to_string(&exe).unwrap(), "new program");
        // a branch that is not there, and an address that is an option: refused
        assert!(fetch_branch(&repo.display().to_string(), "none", &cache).is_err());
        assert!(fetch_branch("--upload-pack=x", "updates", &cache).is_err());
        assert_eq!(
            source_of("git+https://github.com/someone/repo.git#updates"),
            Some("git+https://github.com/someone/repo.git#updates".to_string())
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn an_update_takes_the_program_s_place_and_keeps_the_old_one() {
        let dir = std::env::temp_dir().join(format!("playvice-update-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let (from, at) = (dir.join("from"), dir.join("at"));
        std::fs::create_dir_all(&from).unwrap();
        std::fs::create_dir_all(&at).unwrap();
        let exe = at.join("PlayVice");
        std::fs::write(&exe, "old program").unwrap();
        let name = if cfg!(windows) { "windows" } else { "linux" };
        let source = from.display().to_string();
        // the same version: nothing happens
        std::fs::write(from.join("PlayVice-new"), "new program").unwrap();
        std::fs::write(from.join("latest.txt"), format!("version={VERSION}\n{name}=PlayVice-new {}\n", sha256(b"new program")))
            .unwrap();
        assert_eq!(run(&source, &exe, &dir), Ok(None));
        // a newer one with a wrong checksum: refused, the program stays
        std::fs::write(from.join("latest.txt"), format!("version=9999.0.0\n{name}=PlayVice-new {}\n", sha256(b"another")))
            .unwrap();
        assert!(run(&source, &exe, &dir).is_err());
        assert_eq!(std::fs::read_to_string(&exe).unwrap(), "old program");
        assert!(!at.join("PlayVice.new").exists());
        // a newer one: in the program's place, the old one beside it
        std::fs::write(from.join("latest.txt"), format!("version=9999.0.0\n{name}=PlayVice-new {}\n", sha256(b"new program")))
            .unwrap();
        assert_eq!(run(&source, &exe, &dir), Ok(Some("9999.0.0".to_string())));
        assert_eq!(std::fs::read_to_string(&exe).unwrap(), "new program");
        assert_eq!(std::fs::read_to_string(at.join("PlayVice.old")).unwrap(), "old program");
        clean(&exe);
        assert!(!at.join("PlayVice.old").exists());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
