//! NVIDIA's shader heap on Windows. The driver gives a program 512 MB for its shaders unless its driver profile
//! says otherwise, and that is where the game can crash (0x887A0005). LarpCity, Leila and Vodka each have a command
//! that writes their program's profile (`nv-profile`); it needs administrator rights once. PlayVice starts it when
//! the player asks for it, and Windows asks for permission. Under Proton layers.rs answers for the driver instead.

use std::path::Path;
use std::process::Command;

/// The size for a card: 2048 MB, or 1024 on cards with less than 12 GB.
pub fn size_for(mem_mib: Option<u64>) -> u32 {
    if mem_mib.is_some_and(|m| m >= 11_000) { 2048 } else { 1024 }
}

/// The program's own words for it. Vodka and Suspect have one size, which it knows itself; larp's command also takes the game's
/// program, as its F10 menu does.
fn words(exe: &str, mb: u32) -> String {
    if ["vodka.exe", "vodka-continued.exe", "suspect-classic.exe"].iter().any(|n| exe.eq_ignore_ascii_case(n)) {
        "nvprofile".to_string()
    } else {
        format!("nv-profile --mb {mb} --exe {}", crate::layers::GAME_EXE)
    }
}

/// A text between single quotes for PowerShell, which reads four more signs as a single quote.
fn quoted(text: &str) -> String {
    let mut out = String::from("'");
    for c in text.chars() {
        out.push(c);
        if matches!(c, '\'' | '\u{2018}' | '\u{2019}' | '\u{201A}' | '\u{201B}') {
            out.push(c);
        }
    }
    out.push('\'');
    out
}

/// The PowerShell line that starts the command as administrator and ends with its exit code; 1223 when the player
/// said no to Windows' question.
fn script(exe: &Path, mb: u32) -> String {
    let name = exe.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let dir = exe.parent().unwrap_or(Path::new("."));
    format!(
        "try {{ $p = Start-Process -FilePath {} -ArgumentList {} -WorkingDirectory {} -Verb RunAs -WindowStyle Hidden -Wait -PassThru -ErrorAction Stop }} catch {{ exit 1223 }}; if (-not $p) {{ exit 1223 }}; exit $p.ExitCode",
        quoted(&exe.to_string_lossy()),
        quoted(&words(&name, mb)),
        quoted(&dir.to_string_lossy())
    )
}

/// Sets it for one program, and waits for that.
pub fn set(exe: &Path, mb: u32) -> Result<(), String> {
    if !exe.is_file() {
        return Err("this card is not built yet: press Play once first".into());
    }
    let shell = crate::system::powershell().ok_or("Windows PowerShell was not found")?;
    let mut cmd = Command::new(shell);
    cmd.args(["-NoProfile", "-NonInteractive", "-WindowStyle", "Hidden", "-Command", &script(exe, mb)]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    match cmd.status().map_err(|e| e.to_string())?.code() {
        Some(0) => Ok(()),
        Some(1223) => Err("Windows' question was answered with No".into()),
        Some(3) => Err("NVIDIA's driver settings were not found on this PC".into()),
        code => Err(format!("the program ended with code {}", code.map_or("?".to_string(), |c| c.to_string()))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_program_gets_its_own_words() {
        assert_eq!(words("vodka.exe", 2048), "nvprofile");
        assert_eq!(words("larp.exe", 1024), "nv-profile --mb 1024 --exe game_scarlett_master.exe");
        assert_eq!(
            (size_for(Some(16_311)), size_for(Some(12_282)), size_for(Some(8_192)), size_for(None)),
            (2048, 2048, 1024, 1024)
        );
    }

    #[test]
    fn a_path_cannot_end_its_quotes() {
        assert_eq!(quoted(r"D:\O'Neil\x"), r"'D:\O''Neil\x'");
        assert_eq!(quoted("a\u{2019}b"), "'a\u{2019}\u{2019}b'");
        let s = script(Path::new("/games/it's/larp.exe"), 2048);
        assert!(s.contains("'/games/it''s/larp.exe'") && s.contains("-Verb RunAs") && s.contains("'nv-profile --mb 2048 "));
    }
}
