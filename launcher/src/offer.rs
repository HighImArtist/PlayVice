//! A new stable release is the player's choice. PlayVice finds the releases of LarpCity and Leila by itself (each
//! start reads their tags), but a final release that came after what the chosen card runs is not taken without a
//! word: Play asks once, says what can go wrong, and keeps the answer in data/update-choices.txt (a line for each
//! release: `larp v1.4.0 yes`). "Not now" is no answer: the next start of PlayVice asks again.
//!
//! - LarpCity: the release has a card of its own (larp.rs). Updating is playing that card; the card that was
//!   played stays, with its saves and caches.
//! - Leila: there is one engine. Updating builds the release and puts it in the engine's place (leila.rs).

use std::path::{Path, PathBuf};

use crate::larp::Release;

/// What Play asks about.
#[derive(Clone)]
pub struct Offer {
    /// The line of the choices file: "larp v1.4.0", "leila v2.2.0".
    pub key: String,
    /// "LarpCity 1.4.0", "Leila 2.2.0"
    pub name: String,
    /// What the chosen card runs now: its label.
    pub from: String,
    /// A fork with one engine here, which the release replaces (Leila, Vodka): its name. None for LarpCity,
    /// whose release gets a card of its own.
    pub fork: Option<&'static str>,
    /// The card a yes plays: the release's own (LarpCity) or the chosen one (Leila).
    pub card: String,
}

pub fn larp_key(r: &Release) -> String {
    format!("larp {}", r.tag)
}

fn file(root: &Path) -> PathBuf {
    root.join("data").join("update-choices.txt")
}

fn read(text: &str, key: &str) -> Option<bool> {
    text.lines().rev().find_map(|l| l.trim().strip_prefix(key)?.strip_prefix(' ')).and_then(|v| match v.trim() {
        "yes" => Some(true),
        "no" => Some(false),
        _ => None,
    })
}

/// What the player answered for a release, if anything.
pub fn choice(root: &Path, key: &str) -> Option<bool> {
    read(&std::fs::read_to_string(file(root)).unwrap_or_default(), key)
}

/// Keeps an answer.
pub fn choose(root: &Path, key: &str, yes: bool) {
    let text = std::fs::read_to_string(file(root)).unwrap_or_default();
    let mut out: String = text
        .lines()
        .filter(|l| l.trim().strip_prefix(key).is_none_or(|rest| !rest.starts_with(' ')))
        .map(|l| format!("{l}\n"))
        .collect();
    out.push_str(&format!("{key} {}\n", if yes { "yes" } else { "no" }));
    let _ = std::fs::create_dir_all(root.join("data")).and_then(|_| std::fs::write(file(root), out));
}

/// What can go wrong, said before the player answers: a few words and the sentence behind them.
pub fn risks(fork: Option<&str>) -> Vec<(&'static str, String)> {
    let ready = fork.is_some_and(|name| crate::leila::LINES.iter().any(|l| l.name == name && l.ready));
    let mut v = vec![
        ("It may run worse", "A new release can run slower, look wrong or crash on your PC, also when the one you have runs well. Nobody tried it on your PC.".to_string()),
        if ready { ("Nobody checked it for you", "It is the program its makers publish, and PlayVice only sees that it is the file on their own list. The release you have was looked at before PlayVice offered it; this one was not.".to_string()) } else { ("A long build first", "It is built from its source before it starts. That takes a while (an hour or more on a slow PC) and needs several GB of free disk.".to_string()) },
        ("Stutter at first", "The game makes its pipelines again on the first runs.".to_string()),
    ];
    match fork {
        Some(name) => {
            v.push(("No way back from here", format!("{name} has one engine here: the new one takes its place when its build ends well, and PlayVice cannot bring the old one back. A build that fails leaves the engine you have.")));
            v.push(("Saves stay, settings may not fit", "Your saves and settings are kept. Settings or mods made for the old release may not fit the new one.".to_string()));
        }
        None => v.push(("Going back is one click", "It gets a card of its own with a copy of your saves and settings. The card you play now stays as it is, in the Library.".to_string())),
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_last_answer_for_a_release_counts() {
        let text = "larp v1.4.0 no\nleila v2.2.0 yes\nlarp v1.4.0 yes\nlarp v1.4.0-rc.1 no\n";
        assert_eq!(read(text, "larp v1.4.0"), Some(true));
        assert_eq!(read(text, "leila v2.2.0"), Some(true));
        assert_eq!(read(text, "larp v1.4.0-rc.1"), Some(false));
        assert_eq!(read(text, "larp v1.4"), None);
        assert_eq!(read(text, "leila v2.3.0"), None);
    }

    #[test]
    fn an_answer_is_kept_and_replaced() {
        let root = std::env::temp_dir().join(format!("playvice-offer-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        assert_eq!(choice(&root, "leila v2.2.0"), None);
        choose(&root, "leila v2.2.0", false);
        choose(&root, "larp v1.4.0", true);
        choose(&root, "leila v2.2.0", true);
        assert_eq!(choice(&root, "leila v2.2.0"), Some(true));
        assert_eq!(choice(&root, "larp v1.4.0"), Some(true));
        assert_eq!(std::fs::read_to_string(file(&root)).unwrap().lines().count(), 2);
        let _ = std::fs::remove_dir_all(&root);
    }
}
