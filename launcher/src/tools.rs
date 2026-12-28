//! What a build needs on Windows, and how PlayVice gets it: Git, Rust and Visual Studio's C++ Build Tools, and for
//! Leila Python 3. The window shows which are there and installs the missing ones with winget, Windows' own package
//! installer, with the same packages and options as win-tools.ps1. Nothing is installed without a click on INSTALL.
//! On Linux the build scripts check their tools themselves: there is nothing to show here.

use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

use crate::system;

pub struct Tool {
    pub name: &'static str,
    /// What it is for, for the window.
    pub about: &'static str,
    /// Its name at winget.
    id: &'static str,
    /// What its own installer is told instead of winget's usual words.
    extra: Option<&'static str>,
    /// Where its makers have it, for a PC without winget.
    page: &'static str,
    there: fn() -> bool,
}

impl Tool {
    pub fn there(&self) -> bool {
        (self.there)()
    }

    /// winget's words for it.
    fn words(&self) -> Vec<&'static str> {
        let mut w = vec![
            "install",
            "--id",
            self.id,
            "-e",
            "--source",
            "winget",
            "--accept-package-agreements",
            "--accept-source-agreements",
        ];
        if let Some(extra) = self.extra {
            w.extend(["--override", extra]);
        }
        w
    }
}

pub static GIT: Tool = Tool {
    name: "Git",
    about: "Downloads the source a card is built from.",
    id: "Git.Git",
    extra: None,
    page: "https://git-scm.com/download/win",
    there: system::has_git,
};
pub static RUST: Tool = Tool {
    name: "Rust",
    about: "Compiles that source.",
    id: "Rustlang.Rustup",
    extra: None,
    page: "https://rustup.rs",
    there: system::has_rust,
};
pub static CPP: Tool = Tool {
    name: "Visual Studio C++ Build Tools",
    about: "Microsoft's linker and libraries, which Rust needs on Windows. The big one: several GB, 10 to 20 minutes.",
    id: "Microsoft.VisualStudio.2022.BuildTools",
    extra: Some("--wait --passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"),
    page: "https://aka.ms/vs/17/release/vs_BuildTools.exe",
    there: system::has_cpp,
};
pub static PYTHON: Tool = Tool {
    name: "Python 3",
    about: "Only for building Leila.",
    id: "Python.Python.3.13",
    extra: Some("/passive InstallAllUsers=0 PrependPath=1 Include_test=0"),
    page: "https://www.python.org/downloads/windows/",
    there: system::python,
};

/// The tools a build needs: Leila's own build script also runs Python.
pub fn needed(leila: bool) -> Vec<&'static Tool> {
    let mut v = vec![&GIT, &RUST, &CPP];
    if leila {
        v.push(&PYTHON);
    }
    v
}

/// The ones that are not on this PC. What an installer added to PATH since PlayVice started counts too.
pub fn missing(leila: bool) -> Vec<&'static Tool> {
    let look = || needed(leila).into_iter().filter(|t| !t.there()).collect::<Vec<_>>();
    let first = look();
    if first.is_empty() {
        return first;
    }
    system::refresh_path();
    look()
}

/// What is said when some could not be installed: what to do for each.
fn not_there(left: &[&Tool]) -> String {
    let each: Vec<String> = left
        .iter()
        .map(|t| match t.id {
            // it is there without its C++ part, or it wants a restart first
            id if id == CPP.id => format!("{}: restart the PC and try again. Still missing? Open \"Visual Studio Installer\", press Modify and tick \"Desktop development with C++\", or get it from {}", t.name, t.page),
            _ => format!("{}: get it from {}", t.name, t.page),
        })
        .collect();
    format!("not installed. {}", each.join(". "))
}

/// Installs `list` one after the other, winget's words in `log`. `say` gets what to show, `stop` is asked while it
/// waits. Ends well only when each of them is found on this PC afterwards, whatever winget answered: it also
/// answers with an error for something that was there already.
pub fn install(list: &[&'static Tool], log: &Path, say: &dyn Fn(String), stop: &dyn Fn() -> bool) -> Result<(), String> {
    if system::output(Command::new("winget.exe").arg("--version").stdin(Stdio::null())).is_none() {
        let each: Vec<String> = list.iter().map(|t| format!("{} from {}", t.name, t.page)).collect();
        return Err(format!(
            "winget is not on this PC (Windows' \"App Installer\" from the Microsoft Store has it). Or install these by hand: {}",
            each.join(", ")
        ));
    }
    let mut out = std::fs::File::create(log).map_err(|e| format!("{}: {e}", log.display()))?;
    let count = list.len();
    for (i, tool) in list.iter().enumerate() {
        say(format!(
            "Installing {} ({} of {count}). When Windows asks for permission, click Yes. Nothing to see? Look for a blinking shield in the taskbar.",
            tool.name,
            i + 1
        ));
        let _ = writeln!(out, "== {}: winget {}", tool.name, tool.words().join(" "));
        let handle = || out.try_clone().map(Stdio::from).map_err(|e| e.to_string());
        let mut cmd = Command::new("winget.exe");
        cmd.args(tool.words()).stdin(Stdio::null()).stdout(handle()?).stderr(handle()?);
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x0800_0000);
        }
        let mut child = cmd.spawn().map_err(|e| format!("winget did not start: {e}"))?;
        let code = loop {
            if stop() {
                let _ = child.kill();
                let _ = child.wait();
                return Err("stopped by you".into());
            }
            match child.try_wait() {
                Ok(Some(status)) => break status.code(),
                Ok(None) => std::thread::sleep(std::time::Duration::from_millis(300)),
                Err(e) => return Err(e.to_string()),
            }
        };
        system::refresh_path();
        let _ = writeln!(
            out,
            "== {}: winget ended with {code:?}, {}",
            tool.name,
            if tool.there() { "found on this PC" } else { "not found on this PC" }
        );
    }
    let left: Vec<&Tool> = list.iter().copied().filter(|t| !t.there()).collect();
    if left.is_empty() { Ok(()) } else { Err(not_there(&left)) }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The window and install.cmd get the same packages with the same options.
    #[test]
    fn the_window_installs_what_the_script_installs() {
        let script = include_str!("../win-tools.ps1");
        for t in needed(true) {
            assert!(script.contains(&format!("'{}'", t.id)), "{}", t.id);
            if let Some(extra) = t.extra {
                assert!(script.contains(&format!("'{extra}'")), "{extra}");
            }
            let w = t.words();
            assert_eq!((w[0], w[1], w[2]), ("install", "--id", t.id));
            assert_eq!(w.contains(&"--override"), t.extra.is_some());
        }
        assert_eq!(needed(false).len(), 3);
    }

    /// The whole way on Windows, with stand-ins on PATH for winget, vswhere and PowerShell that only pretend (never on a
    /// PC that is used): `playvice-<...>.exe --ignored stand_ins`.
    #[cfg(windows)]
    #[test]
    #[ignore = "needs stand-ins for winget, vswhere and PowerShell"]
    fn stand_ins_are_installed_and_found() {
        assert_eq!(std::env::var("PLAY_STAND_INS").as_deref(), Ok("1"));
        let log = std::env::temp_dir().join("playvice-tools.log");
        let before = missing(false);
        assert_eq!(before.iter().map(|t| t.name).collect::<Vec<_>>(), [GIT.name, RUST.name, CPP.name]);
        let said = std::cell::RefCell::new(Vec::new());
        assert!(install(&before, &log, &|s| said.borrow_mut().push(s), &|| true).unwrap_err().contains("stopped"));
        said.borrow_mut().clear();
        install(&before, &log, &|s| said.borrow_mut().push(s), &|| false).unwrap();
        assert_eq!(said.borrow().len(), 3);
        assert!(missing(false).is_empty() && crate::system::build_tools());
        println!("{}", std::fs::read_to_string(&log).unwrap());
    }

    #[test]
    fn what_is_missing_is_said_with_where_to_get_it() {
        let said = not_there(&[&GIT, &CPP]);
        assert!(said.contains(GIT.page) && said.contains(CPP.page) && said.contains("restart the PC"));
    }
}
