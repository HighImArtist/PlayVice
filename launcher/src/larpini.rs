//! LarpCity's own settings file (`data/<title>/settings.ini`, the file its F10 menu writes), read for PlayVice's
//! settings page and changed one line at a time, as F10 does it. The file describes itself: over each
//! `key = value` line larp writes what the option is, the values it takes and when a change takes effect. Those
//! comments are the page's texts, so the page shows what the installed larp has, whatever its version.
//! Only a click in the settings page writes here, and only while no game runs (larp writes the file itself then).
//!
//! A build writes that file only once the game has really started, and one of an earlier version keeps the options of that
//! version. So PlayVice carries each build's own list (options/, the file as that build's source writes it): the page
//! shows every option from the start, on every system, and the first pick makes the file.

use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq)]
pub struct Opt {
    pub key: String,
    pub value: String,
    /// The option's name and what it does, from the file's comment (or the list below for a line without one).
    pub title: String,
    pub about: String,
    /// The values it takes, `default` first where larp lists it.
    pub values: Vec<String>,
    /// A whole-number range instead of single values (`0 to 30`).
    pub range: Option<(i64, i64)>,
    /// "Takes effect at once" and the like.
    pub when: String,
    pub section: String,
}

impl Opt {
    /// Whether this is a value the file lists for the option (any, for one without a list).
    pub fn takes(&self, value: &str) -> bool {
        let listed = self.values.iter().any(|v| v.eq_ignore_ascii_case(value));
        let within = self.range.is_some_and(|(lo, hi)| value.parse::<i64>().is_ok_and(|n| (lo..=hi).contains(&n)));
        listed || within || self.values.is_empty() && self.range.is_none()
    }
}

/// What a build's file holds at the version PlayVice takes (options/<fork>.txt).
#[derive(Clone, Copy)]
pub struct List {
    pub text: &'static str,
    /// The build here is at that version: what its file has besides is another version's, and not shown. Else the file
    /// says what there is, and the list only adds to it.
    pub exact: bool,
}

/// The list of a fork, by its key (leila.rs).
pub fn list(key: &str) -> Option<&'static str> {
    Some(match key {
        "larpcity" => include_str!("../options/larpcity.txt"),
        "leila" => include_str!("../options/leila.txt"),
        "suspect" => include_str!("../options/suspect.txt"),
        "vodka" => include_str!("../options/vodka.txt"),
        "vodka092" => include_str!("../options/vodka092.txt"),
        "vodkac" => include_str!("../options/vodkac.txt"),
        _ => return None,
    })
}

/// A file's options beside the build's list. What larp reads at a start only (`[layer]`: folders and budgets, which are
/// no choices from a list) is left out.
fn with_list(mut here: Vec<Opt>, list: Option<List>) -> Vec<Opt> {
    here.retain(|o| o.section != "layer");
    let Some(list) = list else { return here };
    let mut known = parse(list.text).1;
    known.retain(|o| o.section != "layer");
    if !list.exact {
        // (a long scale is written by its ends, "-2.0 to +2.0 in steps of 0.05": the list has each value)
        for o in here.iter_mut().filter(|o| o.values.iter().any(|v| v.contains(" to "))) {
            o.values.retain(|v| !v.contains(" to "));
            let more = known.iter().find(|k| k.key == o.key).map(|k| k.values.clone()).unwrap_or_default();
            o.values.extend(more.into_iter().filter(|v| !v.contains(" to ") && *v != "default"));
        }
        known.retain(|k| here.iter().all(|o| o.key != k.key));
        here.extend(known);
        return here;
    }
    for k in &mut known {
        // (of a key that is there twice the game takes the last)
        let Some(o) = here.iter().rev().find(|o| o.key == k.key) else { continue };
        k.value = o.value.clone();
        if k.range.is_none() && !k.value.is_empty() && !k.values.iter().any(|v| v.eq_ignore_ascii_case(&k.value)) {
            k.values.push(k.value.clone());
        }
    }
    known
}

pub struct File {
    pub path: PathBuf,
    list: Option<List>,
    lines: Vec<String>,
    crlf: bool,
    pub opts: Vec<Opt>,
    /// The file's time when it was read: a newer one is read again.
    stamp: Option<std::time::SystemTime>,
}

/// Options larp writes without a comment (added by a later version to a file an earlier one made):
/// `(key, name, what it does, values)`.
const KNOWN: &[(&str, &str, &str, &str)] = &[
    (
        "first_person",
        "First-person view",
        "See from the character's eyes, on foot and driving. F7 switches it in the game too.",
        "off, on",
    ),
    ("film_grain", "Film grain", "The title's film grain over the picture.", "default, off, on"),
    ("vignette", "Vignette", "The title's darkening towards the picture's corners.", "default, off, on"),
    ("lens_flares", "Lens flares", "The title's lens flares around bright lights.", "default, off, on"),
    (
        "weather_fix",
        "Weather fix",
        "Experimental: un-sticks the title's weather and sets the season of the story's chapter. Read once at the start.",
        "off, on",
    ),
];

/// A `key = value` line: the key, the value without an inline comment.
fn entry(line: &str) -> Option<(&str, &str)> {
    let t = line.trim_start();
    if t.starts_with([';', '#', '[']) {
        return None;
    }
    let (k, v) = t.split_once('=')?;
    let k = k.trim();
    if k.is_empty() || !k.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        return None;
    }
    let v = v.split([';', '#']).next().unwrap_or("").trim();
    Some((k, v))
}

/// A sentence's end in a comment: a full stop before a space or the line's end (not the one in `0.5`).
fn sentence_end(text: &str) -> Option<usize> {
    let b = text.as_bytes();
    (0..b.len()).find(|&i| b[i] == b'.' && (i + 1 == b.len() || b[i + 1] == b' '))
}

fn values_of(list: &str) -> (Vec<String>, Option<(i64, i64)>) {
    let mut values = Vec::new();
    let mut range = None;
    for v in list.split(',').map(str::trim).filter(|v| !v.is_empty()) {
        match v.split_once(" to ").and_then(|(a, b)| Some((a.trim().parse().ok()?, b.trim().parse().ok()?))) {
            Some(r) => range = Some(r),
            None => values.push(v.to_string()),
        }
    }
    (values, range)
}

fn parse(text: &str) -> (Vec<String>, Vec<Opt>) {
    let lines: Vec<String> = text.lines().map(str::to_string).collect();
    let mut opts = Vec::new();
    let mut section = String::new();
    // the comment lines right over the line at hand
    let mut over: Vec<&str> = Vec::new();
    for line in &lines {
        let t = line.trim();
        if let Some(c) = t.strip_prefix(';').or_else(|| t.strip_prefix('#')) {
            over.push(c.trim());
            continue;
        }
        if let Some(name) = t.strip_prefix('[').and_then(|r| r.strip_suffix(']')) {
            section = name.trim().to_string();
        }
        if let Some((key, value)) = entry(line) {
            let mut o = Opt {
                key: key.into(),
                value: value.into(),
                title: String::new(),
                about: String::new(),
                values: vec![],
                range: None,
                when: String::new(),
                section: section.clone(),
            };
            let text: Vec<&str> = over.iter().copied().filter(|c| !c.starts_with("Values:")).collect();
            let text = text.join(" ");
            if let Some(end) = sentence_end(&text) {
                o.title = text[..end].trim().to_string();
                o.about = text[end + 1..].trim().to_string();
            } else {
                o.title = text.trim().to_string();
            }
            if let Some(v) = over.iter().find_map(|c| c.strip_prefix("Values:")) {
                let v = v.trim();
                let end = sentence_end(v).unwrap_or(v.len());
                (o.values, o.range) = values_of(&v[..end]);
                let rest = v.get(end + 1..).unwrap_or("").trim();
                o.when = rest[..sentence_end(rest).map_or(rest.len(), |e| e + 1)]
                    .split(':')
                    .next()
                    .unwrap_or("")
                    .trim()
                    .trim_end_matches('.')
                    .to_string();
            }
            if let Some(k) = KNOWN.iter().find(|k| k.0 == o.key) {
                if o.title.is_empty() {
                    (o.title, o.about) = (k.1.to_string(), k.2.to_string());
                }
                if o.values.is_empty() && o.range.is_none() {
                    o.values = values_of(k.3).0;
                }
            }
            if o.title.is_empty() {
                o.title = o.key.replace('_', " ");
            }
            // (Vodka's name for it)
            if o.key == "rain_fix" {
                o.title = "Weather fix (Rain Fix)".to_string();
            }
            // a value the list lacks (written by hand, or by another version) is still shown as it stands
            if o.range.is_none() && !o.value.is_empty() && !o.values.iter().any(|v| v.eq_ignore_ascii_case(&o.value)) {
                o.values.push(o.value.clone());
            }
            opts.push(o);
        }
        over.clear();
    }
    (lines, opts)
}

impl File {
    pub fn load(path: &Path) -> Option<File> {
        File::load_with(path, None)
    }

    /// The same with the build's own list: without a file yet, every option stands at `default`.
    pub fn load_with(path: &Path, list: Option<List>) -> Option<File> {
        let stamp = std::fs::metadata(path).and_then(|m| m.modified()).ok();
        let text = match std::fs::read_to_string(path) {
            Ok(text) => text,
            // (one that is there and cannot be read is not taken for none)
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => list?.text.to_string(),
            Err(_) => return None,
        };
        let (lines, opts) = parse(&text);
        let opts = with_list(opts, list);
        Some(File { path: path.to_path_buf(), list, crlf: text.contains("\r\n"), lines, opts, stamp })
    }

    /// Whether the build's file is there, or only its list.
    pub fn there(&self) -> bool {
        self.stamp.is_some()
    }

    /// Makes the file with every option as it is shown, where there is none.
    pub fn make(&mut self) -> Result<(), String> {
        self.refresh()?;
        if self.there() { Ok(()) } else { self.write() }
    }

    fn take(&mut self, text: &str) {
        let (lines, opts) = parse(text);
        self.lines = lines;
        self.opts = with_list(opts, self.list);
        self.stamp = std::fs::metadata(&self.path).and_then(|m| m.modified()).ok();
    }

    fn write(&mut self) -> Result<(), String> {
        let end = if self.crlf { "\r\n" } else { "\n" };
        let text = self.lines.join(end) + end;
        let part = self.path.with_extension("ini.part");
        self.path
            .parent()
            .map_or(Ok(()), std::fs::create_dir_all)
            .and_then(|()| std::fs::write(&part, &text))
            .and_then(|()| std::fs::rename(&part, &self.path))
            .map_err(|e| format!("{}: {e}", self.path.display()))?;
        self.take(&text);
        Ok(())
    }

    /// Whether the file on disk is another one than was read (larp's menu wrote it, or it is gone).
    pub fn stale(&self) -> bool {
        std::fs::metadata(&self.path).and_then(|m| m.modified()).ok() != self.stamp
    }

    pub fn get(&self, key: &str) -> Option<&Opt> {
        self.opts.iter().find(|o| o.key == key)
    }

    /// The value of `key`, None for a key the file lacks or one left at `default`.
    pub fn chosen(&self, key: &str) -> Option<&str> {
        self.get(key).map(|o| o.value.as_str()).filter(|v| !v.is_empty() && *v != "default")
    }

    /// Writes `key = value` in the place of the key's line (a new line at the file's first section's end for a key
    /// the file lacks) and the file with it. Every other line stays as it is.
    pub fn set(&mut self, key: &str, value: &str) -> Result<(), String> {
        self.set_all(&[(key.to_string(), value.to_string())])
    }

    /// Reads the file again when it is another one than was read.
    pub fn refresh(&mut self) -> Result<(), String> {
        if self.stale() {
            let text = std::fs::read_to_string(&self.path).map_err(|e| format!("{}: {e}", self.path.display()))?;
            self.crlf = text.contains("\r\n");
            self.take(&text);
        }
        Ok(())
    }

    /// The same for several keys, in one write.
    pub fn set_all(&mut self, list: &[(String, String)]) -> Result<(), String> {
        let plain = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric() || " _./x-+%".contains(c));
        if let Some((key, value)) = list.iter().find(|(k, v)| !plain(k) || !plain(v)) {
            return Err(format!("not a value for the settings file: {key} = {value}"));
        }
        // larp's menu may have written since: its file, with this one change
        self.refresh()?;
        for (key, value) in list {
            self.put(key, value);
        }
        self.write()
    }

    fn put(&mut self, key: &str, value: &str) {
        let new = format!("{key} = {value}");
        // (the last of a key that is there twice: the one the game takes)
        match self.lines.iter().rposition(|l| entry(l).is_some_and(|(k, _)| k == key)) {
            Some(i) => self.lines[i] = new,
            None => {
                // before the second section's header (and the comment over it), else at the end
                let second =
                    self.lines.iter().enumerate().filter(|(_, l)| l.trim_start().starts_with('[')).map(|(i, _)| i).nth(1);
                let mut at = second.unwrap_or(self.lines.len());
                while at > 0 && second.is_some() && self.lines[at - 1].trim_start().starts_with([';', '#']) {
                    at -= 1;
                }
                while at > 0 && self.lines[at - 1].trim().is_empty() {
                    at -= 1;
                }
                self.lines.insert(at, new);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_build_has_its_options_before_its_first_start() {
        let dir = std::env::temp_dir().join(format!("playvice-options-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        for line in [
            &crate::leila::LARPCITY,
            &crate::leila::LEILA,
            &crate::leila::SUSPECT,
            &crate::leila::VODKA,
            &crate::leila::VODKA092,
            &crate::leila::VODKAC,
        ] {
            let list = Some(List { text: list(line.key).unwrap(), exact: true });
            let path = dir.join(line.key).join("data").join("settings.ini");
            let mut f = File::load_with(&path, list).unwrap();
            assert!(!f.there() && f.opts.len() > 100, "{}: {}", line.key, f.opts.len());
            for o in &f.opts {
                assert!(
                    !o.title.is_empty() && o.value == "default" && (o.range.is_some() || o.values.len() > 1),
                    "{}: {o:?}",
                    line.key
                );
                // every value it lists can be written
                let plain = |s: &str| s.chars().all(|c| c.is_ascii_alphanumeric() || " _./x-+%".contains(c));
                assert!(o.values.iter().all(|v| plain(v)), "{}: {o:?}", line.key);
            }
            for key in ["resolution", "frame_rate", "upscaler", "upscaler_mode", "frame_generation", "reflex"] {
                assert!(f.get(key).is_some(), "{} has no {key}", line.key);
            }
            // a pick makes the file, whole, with that one line changed
            f.set("resolution", "1920x1080").unwrap();
            let text = std::fs::read_to_string(&path).unwrap();
            assert!(f.there() && text.contains("\nresolution = 1920x1080\n") && text.lines().count() == f.lines.len());
            assert_eq!(File::load_with(&path, list).unwrap().chosen("resolution"), Some("1920x1080"));
        }
        // a file of an earlier version: the list's options and values, with what the file chose
        let path = dir.join("old.ini");
        std::fs::write(&path, "[picture]\n; Frame-rate cap. X.\n; Values: default, 30, 60. Now.\nframe_rate = 60\ngone = on\n")
            .unwrap();
        let text = list("vodka").unwrap();
        let mut f = File::load_with(&path, Some(List { text, exact: true })).unwrap();
        assert!(f.get("gone").is_none() && f.get("rain_fix").unwrap().title.starts_with("Weather fix"));
        let rate = f.get("frame_rate").unwrap();
        assert!(rate.value == "60" && rate.takes("120"));
        f.set_all(&[("rain_fix".into(), "on".into()), ("frame_rate".into(), "120".into())]).unwrap();
        let text_now = std::fs::read_to_string(&path).unwrap();
        assert!(["rain_fix = on", "frame_rate = 120", "gone = on"].iter().all(|l| text_now.lines().any(|t| t == *l)));
        // of a later version than the list: what the file has comes first
        let f = File::load_with(&path, Some(List { text, exact: false })).unwrap();
        assert!(f.get("gone").is_some() && f.get("resolution").is_some() && !f.get("frame_rate").unwrap().takes("40"));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    const SAMPLE: &str = "; The compatibility layer's settings for this title.\n;\n; Unknown keys are ignored.\n\n; Settings whose effect was read in the title's code.\n[picture]\n\n; Frame-rate cap. Frames a second the title aims for: the frame interval it asks for.\n; Values: default, 30, 40, 60. Takes effect at once. LARP_FRAME_RATE wins over it.\nframe_rate = 30\n\n; Upscaler sharpening. Sharpening of the upscaled picture: FSR's own under FSR.\n; Values: default, off, 0.1, 0.5, 1. Takes effect at once. LARP_SHARPENING wins over it.\nupscaler_sharpening = default\n\n; Resolution. Output size the title renders at.\n; Values: default, 1920x1080, 1280x720. Takes effect at the next start (the title makes its window then).\nresolution = 1920x1080\n\n; Gamma. The picture's gamma, 2.4 at the title's default of 15 (gamma x 0.0533 + 1.6).\n; Values: default, 0 to 30. Takes effect at once.\ngamma = default\n\n; Upscaler mode. Render size while DLSS or FSR upscales.\n; Values: default, quality, balanced, performance, ultra performance. Takes effect at once: the title makes its renderer's resources again. LARP_UPSCALER_SCALE wins over it.\nupscaler_mode = quality\nfirst_person = off\nweather_fix = on\n\n; Untested: settings the title reads whose effect on this host is not known.\n[untested]\n\n; Sun shadow quality. Quality of the sun's shadows.\n; Values: default, low, medium, high, ultra. Takes effect at once: the title makes its renderer's resources again.\ndirectional_shadow_quality = default\n";

    #[test]
    fn the_file_s_comments_are_the_options_texts() {
        let (_, opts) = parse(SAMPLE);
        let keys: Vec<&str> = opts.iter().map(|o| o.key.as_str()).collect();
        assert_eq!(
            keys,
            [
                "frame_rate",
                "upscaler_sharpening",
                "resolution",
                "gamma",
                "upscaler_mode",
                "first_person",
                "weather_fix",
                "directional_shadow_quality"
            ]
        );
        let o = &opts[0];
        assert_eq!((o.title.as_str(), o.value.as_str(), o.section.as_str()), ("Frame-rate cap", "30", "picture"));
        assert_eq!(o.about, "Frames a second the title aims for: the frame interval it asks for.");
        assert_eq!(o.values, ["default", "30", "40", "60"]);
        assert_eq!(o.when, "Takes effect at once");
        // a full stop inside a number ends no sentence
        assert_eq!(opts[1].values, ["default", "off", "0.1", "0.5", "1"]);
        assert_eq!(opts[2].when, "Takes effect at the next start (the title makes its window then)");
        assert_eq!((opts[3].values.clone(), opts[3].range), (vec!["default".to_string()], Some((0, 30))));
        assert!(opts[3].about.starts_with("The picture's gamma, 2.4 at"));
        assert_eq!(opts[4].values.last().unwrap(), "ultra performance");
        assert_eq!(opts[4].when, "Takes effect at once");
        // a line without a comment: from the list here
        assert_eq!(
            (opts[5].title.as_str(), opts[5].values.clone()),
            ("First-person view", vec!["off".to_string(), "on".to_string()])
        );
        assert_eq!(opts[7].section, "untested");
    }

    #[test]
    fn one_line_changes_and_the_rest_stays() {
        let dir = std::env::temp_dir().join(format!("playvice-ini-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("settings.ini");
        std::fs::write(&path, SAMPLE.replace('\n', "\r\n")).unwrap();
        let mut f = File::load(&path).unwrap();
        assert_eq!(f.chosen("frame_rate"), Some("30"));
        assert_eq!(f.chosen("gamma"), None);
        f.set("frame_rate", "60").unwrap();
        f.set("upscaler_mode", "ultra performance").unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert_eq!(
            text,
            SAMPLE
                .replace("frame_rate = 30", "frame_rate = 60")
                .replace("upscaler_mode = quality", "upscaler_mode = ultra performance")
                .replace('\n', "\r\n")
        );
        assert_eq!(f.chosen("frame_rate"), Some("60"));
        // a key the file lacks goes to the first section's end
        f.set("vignette", "off").unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains("weather_fix = on\r\nvignette = off\r\n\r\n; Untested"));
        assert_eq!(f.get("vignette").unwrap().title, "Vignette");
        // what larp wrote in between is kept
        std::fs::write(&path, text.replace("resolution = 1920x1080", "resolution = 1280x720")).unwrap();
        f.stamp = None;
        f.set("frame_rate", "40").unwrap();
        assert_eq!((f.chosen("resolution"), f.chosen("frame_rate")), (Some("1280x720"), Some("40")));
        assert!(f.set("frame_rate", "4;0").is_err() && f.set("a=b", "1").is_err());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
