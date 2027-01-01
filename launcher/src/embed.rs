//! The build scripts, carried inside the program: PlayVice.exe by itself is enough. Where no copy of the repository
//! is on this PC, the scripts are written to `scripts/` in PlayVice's folder (again whenever the program has newer
//! ones) and a card is built with them as it is from the repository.

use std::path::{Path, PathBuf};

/// `(path under scripts/, the file)`: what build-all and build-fork read beside themselves.
const FILES: &[(&str, &[u8])] = &[
    ("LICENSE", include_bytes!("../../LICENSE")),
    ("launcher/build-all.cmd", include_bytes!("../build-all.cmd")),
    ("launcher/build-all.ps1", include_bytes!("../build-all.ps1")),
    ("launcher/build-all.sh", include_bytes!("../build-all.sh")),
    ("launcher/build-fork.cmd", include_bytes!("../build-fork.cmd")),
    ("launcher/build-fork.ps1", include_bytes!("../build-fork.ps1")),
    ("launcher/build-fork.sh", include_bytes!("../build-fork.sh")),
    ("launcher/win-tools.ps1", include_bytes!("../win-tools.ps1")),
    ("launcher/sources.txt", include_bytes!("../sources.txt")),
    ("launcher/forks.txt", include_bytes!("../forks.txt")),
    ("launcher/PACKAGE-README.txt", include_bytes!("../PACKAGE-README.txt")),
    ("launcher/assets/OFL-barlow.txt", include_bytes!("../assets/OFL-barlow.txt")),
    ("launcher/assets/OFL-michroma.txt", include_bytes!("../assets/OFL-michroma.txt")),
    ("launcher/assets/OFL-coveredbyyourgrace.txt", include_bytes!("../assets/OFL-coveredbyyourgrace.txt")),
];

/// Writes the scripts to `root/scripts` (only the files that differ from the program's) and gives that folder: it
/// stands in for the repository. None when a file could not be written.
pub fn unpack(root: &Path) -> Option<PathBuf> {
    let dir = root.join("scripts");
    for (name, bytes) in FILES {
        let file = dir.join(name);
        if std::fs::read(&file).is_ok_and(|have| have == *bytes) {
            continue;
        }
        std::fs::create_dir_all(file.parent()?).ok()?;
        std::fs::write(&file, bytes).ok()?;
        #[cfg(unix)]
        if name.ends_with(".sh") {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o755));
        }
    }
    Some(dir)
}

/// Whether a folder has the build scripts.
pub fn scripts_in(source: &Path) -> bool {
    source.join("launcher").join("build-fork.sh").is_file()
}

/// The repository in or beside PlayVice's folder `root`: the folder (or link) `source`, else the one source.txt names;
/// not one of an earlier PlayVice ("no part named ...").
/// Both are written by build-all after a build and may name `scripts/` itself, the copy an earlier version unpacked
/// there. That is no repository: taken for one it would never be written again, and after an update its scripts would
/// still be those of the version that came first. Such a copy has no launcher/Cargo.toml, wherever it lies.
pub fn repository(root: &Path) -> Option<PathBuf> {
    let named =
        std::fs::read_to_string(root.join("source.txt")).ok().map(|t| PathBuf::from(t.trim())).filter(|p| p.is_absolute());
    let whole = |s: &PathBuf| scripts_in(s) && s.join("launcher").join("Cargo.toml").is_file() && !older(s);
    [Some(root.join("source")), named].into_iter().flatten().find(whole)
}

/// Whether the repository `source` is of an earlier PlayVice than this program: its launcher/Cargo.toml names a
/// lower version. So it is in a package of an earlier version whose PlayVice.exe was updated or swapped: its build
/// scripts do not know this program's cards. False where no version can be read.
pub fn older(source: &Path) -> bool {
    let Ok(text) = std::fs::read_to_string(source.join("launcher").join("Cargo.toml")) else { return false };
    let version = text.lines().map(str::trim).take_while(|l| !l.starts_with("[dependencies")).find_map(|l| {
        let (key, value) = l.split_once('=')?;
        (key.trim() == "version").then(|| value.trim().trim_matches('"').to_string())
    });
    version.is_some_and(|theirs| crate::update::newer(crate::update::VERSION, &theirs))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_repository_of_an_earlier_playvice_is_older() {
        let root = std::env::temp_dir().join(format!("playvice-older-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let toml = root.join("launcher").join("Cargo.toml");
        std::fs::create_dir_all(toml.parent().unwrap()).unwrap();
        // no file, a file without a version: not called older
        assert!(!older(&root));
        std::fs::write(&toml, "[package]\nname = \"playvice\"\n").unwrap();
        assert!(!older(&root));
        let with = |v: &str| {
            std::fs::write(&toml, format!("[package]\nname = \"playvice\"\nversion = \"{v}\"\nedition = \"2024\"\n\n[dependencies]\nversion = \"0.0.1\"\n")).unwrap()
        };
        with("1.0.0");
        assert!(older(&root));
        with(crate::update::VERSION);
        assert!(!older(&root));
        with("99.0.0");
        assert!(!older(&root));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn the_scripts_of_an_earlier_version_are_not_taken_for_a_repository() {
        let root = std::env::temp_dir().join(format!("playvice-scripts-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        // what an earlier version unpacked, and what its first build wrote
        let dir = unpack(&root).unwrap();
        std::fs::write(dir.join("launcher/build-all.ps1"), "of an earlier version").unwrap();
        std::fs::write(root.join("source.txt"), format!("{}\n", dir.display())).unwrap();
        assert!(scripts_in(&dir) && repository(&root).is_none());
        // so this version's are written in their place
        assert_eq!(unpack(&root), Some(dir.clone()));
        assert!(std::fs::read(dir.join("launcher/build-all.ps1")).unwrap().starts_with(FILES[2].1));
        // the copy of another PlayVice folder (this one was moved or copied) is none either
        let other = root.join("other");
        std::fs::write(root.join("source.txt"), format!("{}\n", unpack(&other).unwrap().display())).unwrap();
        assert!(repository(&root).is_none());
        // a whole repository is, unless an earlier one; the folder `source` comes first
        let whole = |at: &Path, version: &str| {
            std::fs::create_dir_all(at.join("launcher")).unwrap();
            std::fs::write(at.join("launcher/build-fork.sh"), "").unwrap();
            std::fs::write(at.join("launcher/Cargo.toml"), format!("[package]\nversion = \"{version}\"\n")).unwrap();
        };
        let (beside, named) = (root.join("source"), root.join("repo"));
        whole(&named, crate::update::VERSION);
        std::fs::write(root.join("source.txt"), format!("{}\n", named.display())).unwrap();
        assert_eq!(repository(&root), Some(named.clone()));
        whole(&beside, "1.0.0");
        assert_eq!(repository(&root), Some(named));
        whole(&beside, crate::update::VERSION);
        assert_eq!(repository(&root), Some(beside));
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn the_scripts_are_written_once_and_again_when_they_differ() {
        let root = std::env::temp_dir().join(format!("playvice-embed-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let dir = unpack(&root).unwrap();
        assert_eq!(dir, root.join("scripts"));
        for name in [
            "launcher/build-all.ps1",
            "launcher/build-fork.sh",
            "launcher/sources.txt",
            "LICENSE",
            "launcher/assets/OFL-barlow.txt",
        ] {
            assert!(dir.join(name).is_file(), "{name}");
        }
        // an older copy is replaced, a file of the user's beside them is left
        std::fs::write(dir.join("launcher/sources.txt"), "old").unwrap();
        std::fs::write(dir.join("launcher/mine.txt"), "mine").unwrap();
        unpack(&root).unwrap();
        assert!(std::fs::read(dir.join("launcher/sources.txt")).unwrap().len() > 3);
        assert_eq!(std::fs::read_to_string(dir.join("launcher/mine.txt")).unwrap(), "mine");
        std::fs::remove_dir_all(&root).unwrap();
    }
}
