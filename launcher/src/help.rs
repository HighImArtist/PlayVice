//! COPY LOG: one text with what somebody who helps needs (PlayVice's version, the PC, the card, the newest log),
//! without the player's name in it. It goes to the clipboard; nothing is sent anywhere.

use std::path::{Path, PathBuf};

/// The lines of a log's beginning and of its end that go along, and the longest a line may be.
const HEAD: usize = 60;
const TAIL: usize = 160;
const WIDE: usize = 400;

/// The newest log of a start or a build.
pub fn newest_log(root: &Path) -> Option<PathBuf> {
    let logs = std::fs::read_dir(root.join("data").join("logs")).ok()?;
    logs.flatten()
        .filter(|e| e.path().extension().is_some_and(|x| x == "log"))
        .filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.path())))
        .max()
        .map(|(_, p)| p)
}

/// The beginning and the end of a log.
fn ends(text: &str) -> String {
    let lines: Vec<String> = text.lines().map(|l| l.trim_end().chars().take(WIDE).collect()).collect();
    if lines.len() <= HEAD + TAIL {
        return lines.join("\n");
    }
    format!(
        "{}\n[... {} lines left out ...]\n{}",
        lines[..HEAD].join("\n"),
        lines.len() - HEAD - TAIL,
        lines[lines.len() - TAIL..].join("\n")
    )
}

/// The names that say who this is: the user's, their folder's and the PC's.
pub fn names() -> Vec<String> {
    let mut v: Vec<String> =
        ["USERNAME", "USER", "LOGNAME", "COMPUTERNAME", "HOSTNAME"].iter().filter_map(|k| std::env::var(k).ok()).collect();
    v.extend(crate::system::home().file_name().map(|n| n.to_string_lossy().into_owned()));
    v.extend(std::fs::read_to_string("/etc/hostname").ok());
    let mut v: Vec<String> = v.into_iter().map(|n| n.trim().to_string()).filter(|n| n.chars().count() >= 2).collect();
    // the longest first: "anna" does not cut "anna-pc" in two
    v.sort_by_key(|n| std::cmp::Reverse(n.len()));
    v.dedup();
    v
}

/// A text without those names: the folder after `Users` or `home` in a path, whoever's it is, and each of `names`
/// where it stands as a word, in capitals or not.
pub fn redact(text: &str, names: &[String]) -> String {
    let chars: Vec<char> = text.chars().collect();
    let same = |a: char, b: char| a == b || a.to_lowercase().eq(b.to_lowercase());
    let at = |i: usize, word: &str| {
        let mut n = i;
        for w in word.chars() {
            if !chars.get(n).is_some_and(|c| same(*c, w)) {
                return None;
            }
            n += 1;
        }
        Some(n)
    };
    let slash = |c: char| c == '\\' || c == '/';
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < chars.len() {
        // \Users\name\ and /home/name/, also with the doubled strokes some logs write
        if slash(chars[i])
            && let Some(mut n) =
                at(i + 1, "users").or_else(|| at(i + 1, "home")).filter(|n| chars.get(*n).is_some_and(|c| slash(*c)))
        {
            while chars.get(n).is_some_and(|c| slash(*c)) {
                n += 1;
            }
            out.extend(&chars[i..n]);
            let start = n;
            while chars.get(n).is_some_and(|c| !slash(*c) && !"\"'<>|:*?\n\r\t;,".contains(*c)) {
                n += 1;
            }
            // a path that ends there goes on in words: only its first word is the name then
            if !chars.get(n).is_some_and(|c| slash(*c)) {
                n = (start..n).find(|k| chars[*k] == ' ').unwrap_or(n);
            }
            if n > start {
                out.push_str("<user>");
            }
            i = n;
            continue;
        }
        let begins = i == 0 || !chars[i - 1].is_alphanumeric();
        let found = names
            .iter()
            .filter(|_| begins)
            .find_map(|name| at(i, name).filter(|n| !chars.get(*n).is_some_and(|c| c.is_alphanumeric())));
        match found {
            Some(n) => {
                out.push_str("<user>");
                i = n;
            }
            None => {
                out.push(chars[i]);
                i += 1;
            }
        }
    }
    out
}

/// The whole text: `facts` a line each, then the newest log's name and its two ends.
pub fn text(facts: &[String], log: Option<&Path>, names: &[String]) -> String {
    let mut t = facts.join("\n");
    match log.map(|l| (l, std::fs::read(l))) {
        Some((l, Ok(bytes))) => {
            let name = l.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            // no fence of the log's own may end the one around it
            t.push_str(&format!("\n\nLog {name}:\n```\n{}\n```\n", ends(&String::from_utf8_lossy(&bytes)).replace("```", "'''")));
        }
        Some((_, Err(e))) => t.push_str(&format!("\n\nThe log could not be read: {e}\n")),
        None => t.push_str("\n\nNo log yet: nothing was started or built.\n"),
    }
    redact(&t, names)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nobodys_name_is_in_the_text() {
        let names = vec!["annas-pc".to_string(), "Anna".to_string()];
        let r = |t: &str| redact(t, &names);
        assert_eq!(r(r"C:\Users\Anna de Vries\AppData\x"), r"C:\Users\<user>\AppData\x");
        assert_eq!(r(r"c:\\users\\ANNA\\x"), r"c:\\users\\<user>\\x");
        assert_eq!(r("Z:/home/bob/game and more"), "Z:/home/<user>/game and more");
        assert_eq!(r("cannot open C:\\Users\\bob now"), "cannot open C:\\Users\\<user> now");
        assert_eq!(r("host ANNAS-PC, anna!"), "host <user>, <user>!");
        // a word with the name in it, and an ordinary path, stay
        assert_eq!(r("savannah annabel /homework/x D:\\Games\\x"), "savannah annabel /homework/x D:\\Games\\x");
        assert_eq!(r("ends in /home/"), "ends in /home/");
        assert_eq!(r("é ü 漢"), "é ü 漢");
    }

    #[test]
    fn a_long_log_keeps_its_two_ends() {
        let log: String = (0..1000).map(|n| format!("line {n}\n")).collect();
        let e = ends(&log);
        assert!(e.starts_with("line 0\n") && e.ends_with("line 999") && e.contains("[... 780 lines left out ...]"));
        assert_eq!(ends("a\nb"), "a\nb");
        assert!(text(&["PlayVice".into()], None, &[]).contains("No log yet"));
    }
}
