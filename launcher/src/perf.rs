//! Frame rates, as the layer itself counts them. Every five seconds a LarpCity build (and Leila, which is one)
//! writes two lines to its log: how many frames it showed a second over that time, and how the times between two
//! frames were spread (shortest, median, 95th and 99th percentile, longest). Nothing here measures: these are the
//! layer's own figures, read from the log of the start that is going on (the line at the bottom of the window) and
//! from the last session's log (Settings, This PC).
//!
//! A line counts as "in the game's world" from 1000 draws a frame on; the menus and the loading screens, which run
//! at the cap with a few dozen draws, would make every session look better than it played.

use std::io::{BufRead, BufReader, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

/// Draws a frame from which a line is taken as play, not a menu.
const WORLD_DRAWS: u32 = 1000;
/// A session shorter than this many five-second lines in the world says too little.
const ENOUGH: usize = 6;

/// One five-second line of the log, with the spread of frame times that came with it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Window {
    pub fps: f32,
    pub ms: f32,
    pub draws: u32,
    /// How busy the card was, in percent, when the line says so.
    pub card: Option<u8>,
    /// Times between two frames: the median, the 99th percentile and the longest (ms).
    pub median_ms: Option<f32>,
    pub p99_ms: Option<f32>,
    pub longest_ms: Option<f32>,
}

impl Window {
    pub fn in_world(&self) -> bool {
        self.draws >= WORLD_DRAWS
    }
    /// The frame rate of the slowest one frame in a hundred, when the log gave the spread.
    pub fn slow_fps(&self) -> Option<f32> {
        self.p99_ms.filter(|ms| *ms > 0.0).map(|ms| 1000.0 / ms)
    }
}

/// A line without the colour codes a terminal log carries.
fn plain(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut chars = line.chars();
    while let Some(c) = chars.next() {
        if c == '\u{1b}' {
            for d in chars.by_ref() {
                if d.is_ascii_alphabetic() {
                    break;
                }
            }
        } else {
            out.push(c);
        }
    }
    out
}

/// The number that ends just before `at` in `text`.
fn number_before(text: &str, at: usize) -> Option<f32> {
    let head = &text[..at];
    let start = head.rfind(|c: char| !(c.is_ascii_digit() || c == '.')).map_or(0, |i| i + 1);
    head[start..].parse().ok()
}

/// The number that starts right after `after` in `text`.
fn number_after(text: &str, after: &str) -> Option<f32> {
    let rest = &text[text.find(after)? + after.len()..];
    let end = rest.find(|c: char| !(c.is_ascii_digit() || c == '.')).unwrap_or(rest.len());
    rest[..end].parse().ok()
}

/// "... 60.0 fps, 16.7 ms/frame (...), 19 draws/frame; ...; the card about 8% busy"
fn rate_line(line: &str) -> Option<Window> {
    let at = line.find(" fps, ")?;
    let ms_at = line.find(" ms/frame")?;
    let fps = number_before(line, at)?;
    let ms = number_before(line, ms_at)?;
    let draws = line.find(" draws").and_then(|i| number_before(line, i)).unwrap_or(0.0) as u32;
    let card = number_after(line, "the card about ").map(|n| n.clamp(0.0, 100.0) as u8);
    Some(Window { fps, ms, draws, card, ..Default::default() })
}

/// "times between presents over 303 frames: shortest 13.9 ms, median 16.7, 95th percentile 17.0, 99th 17.4, longest 19.1; ..."
fn spread_line(line: &str) -> Option<(f32, f32, f32)> {
    let rest = &line[line.find("times between presents")?..];
    let rest = rest.split(';').next()?;
    Some((number_after(rest, "median ")?, number_after(rest, "99th ")?, number_after(rest, "longest ")?))
}

/// Every five-second line of a log's text, each with the spread written just before it.
fn windows(lines: impl Iterator<Item = String>) -> Vec<Window> {
    let mut out = Vec::new();
    let mut spread = None;
    for raw in lines {
        if !raw.contains("fps, ") && !raw.contains("times between presents") {
            continue;
        }
        let line = plain(&raw);
        if let Some(s) = spread_line(&line) {
            spread = Some(s);
        } else if let Some(mut w) = rate_line(&line) {
            if let Some((median, p99, longest)) = spread.take() {
                (w.median_ms, w.p99_ms, w.longest_ms) = (Some(median), Some(p99), Some(longest));
            }
            out.push(w);
        }
    }
    out
}

fn lines_of(bytes: &[u8]) -> impl Iterator<Item = String> + '_ {
    bytes.split(|b| *b == b'\n').map(|l| String::from_utf8_lossy(l).into_owned())
}

/// The newest line of a log that is being written now: none when the log has stood still for a while (the game
/// is loading, or has ended).
pub fn live(log: &Path) -> Option<Window> {
    let mut file = std::fs::File::open(log).ok()?;
    let meta = file.metadata().ok()?;
    if meta.modified().ok()?.elapsed().unwrap_or_default() > Duration::from_secs(14) {
        return None;
    }
    let from = meta.len().saturating_sub(24 * 1024);
    file.seek(SeekFrom::Start(from)).ok()?;
    let mut tail = Vec::new();
    file.read_to_end(&mut tail).ok()?;
    windows(lines_of(&tail)).pop()
}

/// What a session came to, over its lines in the game's world.
#[derive(Clone, Debug, PartialEq)]
pub struct Session {
    /// Frames a second: the middle line, and the lines a tenth from the bottom and from the top.
    pub median: f32,
    pub low: f32,
    pub high: f32,
    /// The frame rate of the slowest frame in a hundred, in the middle five seconds of the session.
    pub slow: Option<f32>,
    /// The longest time between two frames (ms) in the session.
    pub longest_ms: Option<f32>,
    /// How many five-second lines that is.
    pub samples: usize,
    pub when: SystemTime,
    pub file: PathBuf,
}

impl Session {
    pub fn minutes(&self) -> f32 {
        self.samples as f32 * 5.0 / 60.0
    }
    /// A word for the middle frame rate and how good it is, from 0 (poor) to 4. The title is made for 30 frames a
    /// second on its console, so a session at that pace is a good one.
    pub fn grade(&self) -> (&'static str, u8) {
        match self.median {
            m if m >= 48.0 => ("SMOOTH", 4),
            m if m >= 29.0 => ("GOOD", 3),
            m if m >= 22.0 => ("PLAYABLE", 2),
            m if m >= 15.0 => ("LOW", 1),
            _ => ("STRUGGLES", 0),
        }
    }
}

fn at(sorted: &[f32], q: f32) -> f32 {
    sorted[((sorted.len() - 1) as f32 * q).round() as usize]
}

fn summed(all: &[Window], when: SystemTime, file: &Path, skip: usize) -> Option<Session> {
    let world: Vec<&Window> = all.iter().filter(|w| w.in_world()).skip(skip).collect();
    if world.len() < ENOUGH {
        return None;
    }
    let mut fps: Vec<f32> = world.iter().map(|w| w.fps).collect();
    fps.sort_by(f32::total_cmp);
    let mut slow: Vec<f32> = world.iter().filter_map(|w| w.slow_fps()).collect();
    slow.sort_by(f32::total_cmp);
    let longest_ms = world.iter().filter_map(|w| w.longest_ms).max_by(f32::total_cmp);
    Some(Session { median: at(&fps, 0.5), low: at(&fps, 0.1), high: at(&fps, 0.9), slow: (!slow.is_empty()).then(|| at(&slow, 0.5)), longest_ms, samples: world.len(), when, file: file.to_path_buf() })
}

/// A whole log, summed up; none when it holds less than half a minute in the game's world.
pub fn session(log: &Path) -> Option<Session> {
    session_after(log, 0)
}

/// The same without the first `skip` five-second lines in the world: a measurement leaves out the half minute in
/// which the world is still coming in.
pub fn session_after(log: &Path, skip: usize) -> Option<Session> {
    let file = std::fs::File::open(log).ok()?;
    let when = file.metadata().ok()?.modified().ok()?;
    let lines = BufReader::new(file).split(b'\n').map_while(Result::ok).map(|l| String::from_utf8_lossy(&l).into_owned());
    summed(&windows(lines), when, log, skip)
}

/// The logs a card's starts wrote, the newest first: on Linux one a start in its data folder's logs/
/// (`play-<card>-<time>.log`), on Windows PlayVice's own of each start (`data/logs/<card>-<time>.log`).
pub fn logs(root: &Path, folder: &str, ids: &[&str]) -> Vec<PathBuf> {
    let mut found: Vec<(SystemTime, PathBuf)> = Vec::new();
    let mut take = |dir: PathBuf, fits: &dyn Fn(&str) -> bool| {
        for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            let name = e.file_name().to_string_lossy().into_owned();
            if name.ends_with(".log") && fits(&name) {
                if let Ok(t) = e.metadata().and_then(|m| m.modified()) {
                    found.push((t, e.path()));
                }
            }
        }
    };
    take(root.join("data").join(folder).join("logs"), &|n| n.starts_with("play-"));
    take(root.join("data").join("logs"), &|n| ids.iter().any(|id| n.strip_prefix(id).is_some_and(|r| r.starts_with('-'))));
    found.sort_by(|a, b| b.0.cmp(&a.0));
    found.into_iter().map(|(_, p)| p).collect()
}

/// What a measurement came to (`PlayVice --measure`, or MEASURE under Settings, This PC): the same scene every time,
/// frame generation off, the frame cap at 60. One line each in data/measure.txt.
#[derive(Clone, Debug, PartialEq)]
pub struct Measured {
    /// Seconds since 1970.
    pub when: u64,
    pub id: String,
    pub label: String,
    pub median: f32,
    pub low: f32,
    pub high: f32,
    pub slow: Option<f32>,
    pub samples: usize,
    /// How busy the card was in the world, in percent (the middle line), and the most video memory the layer's
    /// log named as in use (MB): what tells a weaker card whether it has room.
    pub card: Option<u8>,
    pub mem_mb: Option<u32>,
}

/// The card's part of a log: how busy it was in the world (the middle line) and the most of its memory in use (MB,
/// from the layer's line a minute: "the card's own in use 9091").
pub fn card_use(log: &Path) -> (Option<u8>, Option<u32>) {
    let text = std::fs::read(log)
        .map(|b| String::from_utf8_lossy(&b).into_owned())
        .unwrap_or_default();
    let mut busy: Vec<u8> = windows(text.lines().map(str::to_string))
        .iter()
        .filter(|w| w.in_world())
        .filter_map(|w| w.card)
        .collect();
    busy.sort_unstable();
    let mem = text
        .lines()
        .filter(|l| l.contains("in the world"))
        .filter_map(|l| number_after(l, "the card's own in use "))
        .map(|n| n as u32)
        .max();
    (busy.get(busy.len() / 2).copied(), mem)
}

impl Measured {
    pub fn text(&self) -> String {
        let slow = self
            .slow
            .map(|s| format!(", the slowest frame in a hundred at {s:.0} fps"))
            .unwrap_or_default();
        format!(
            "{}: {:.1} fps (usually {:.0} to {:.0}{slow}), over {:.0} seconds in the world{}",
            self.label,
            self.median,
            self.low,
            self.high,
            self.samples as f32 * 5.0,
            self.card_text()
        )
    }

    /// "; the card 86% busy, 9.1 GB of its memory in use", as far as the log said.
    pub fn card_text(&self) -> String {
        match (self.card, self.mem_mb) {
            (Some(c), Some(m)) => format!(
                "; the card {c}% busy, {:.1} GB of its memory in use",
                m as f32 / 1024.0
            ),
            (Some(c), None) => format!("; the card {c}% busy"),
            (None, Some(m)) => format!("; {:.1} GB of the card's memory in use", m as f32 / 1024.0),
            (None, None) => String::new(),
        }
    }

    fn line(&self) -> String {
        let opt = |v: Option<String>| v.unwrap_or_default();
        format!(
            "{}\t{}\t{}\t{:.2}\t{:.2}\t{:.2}\t{}\t{}\t{}\t{}",
            self.when,
            self.id,
            self.label.replace('\t', " "),
            self.median,
            self.low,
            self.high,
            opt(self.slow.map(|s| format!("{s:.2}"))),
            self.samples,
            opt(self.card.map(|c| c.to_string())),
            opt(self.mem_mb.map(|m| m.to_string()))
        )
    }

    fn parse(line: &str) -> Option<Measured> {
        let f: Vec<&str> = line.split('\t').collect();
        let [when, id, label, median, low, high, slow, samples, card, mem] = f.as_slice() else {
            return None;
        };
        Some(Measured {
            when: when.parse().ok()?,
            id: id.to_string(),
            label: label.to_string(),
            median: median.parse().ok()?,
            low: low.parse().ok()?,
            high: high.parse().ok()?,
            slow: slow.parse().ok(),
            samples: samples.parse().ok()?,
            card: card.parse().ok(),
            mem_mb: mem.parse().ok(),
        })
    }
}

fn measure_file(root: &Path) -> PathBuf {
    root.join("data").join("measure.txt")
}

/// Adds a measurement to data/measure.txt.
pub fn keep(root: &Path, m: &Measured) {
    use std::io::Write;
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(measure_file(root))
    {
        let _ = writeln!(f, "{}", m.line());
    }
}

/// The measurements kept, the newest first.
pub fn measured(root: &Path) -> Vec<Measured> {
    let mut all: Vec<Measured> = std::fs::read_to_string(measure_file(root))
        .unwrap_or_default()
        .lines()
        .filter_map(Measured::parse)
        .collect();
    all.reverse();
    all
}

/// The last session of a card that says enough: the newest of its logs with half a minute in the world, looked for
/// in its last few.
pub fn last_session(root: &Path, folder: &str, ids: &[&str]) -> Option<Session> {
    logs(root, folder, ids).iter().take(6).find_map(|l| session(l))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_measurement_is_kept_as_one_line_and_read_back_newest_first() {
        let root = std::env::temp_dir().join(format!("playvice-measure-{}", std::process::id()));
        std::fs::create_dir_all(root.join("data")).unwrap();
        let a = Measured {
            when: 10,
            id: "cnf-1-3-1-s".into(),
            label: "LarpCity 1.3.1 (Series S)".into(),
            median: 33.25,
            low: 31.5,
            high: 34.0,
            slow: Some(24.5),
            samples: 24,
            card: Some(86),
            mem_mb: Some(9091),
        };
        let b = Measured {
            when: 20,
            id: "cnf-sniff-s".into(),
            label: "Sniff (Series S)".into(),
            median: 35.0,
            low: 33.0,
            high: 36.0,
            slow: None,
            samples: 23,
            card: None,
            mem_mb: None,
        };
        keep(&root, &a);
        keep(&root, &b);
        assert_eq!(measured(&root), vec![b.clone(), a.clone()]);
        assert_eq!(
            a.text(),
            "LarpCity 1.3.1 (Series S): 33.2 fps (usually 32 to 34, the slowest frame in a hundred at 24 fps), over 120 seconds in the world; the card 86% busy, 8.9 GB of its memory in use"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    const RATE: &str = "2026-12-11T01:50:37.563357Z  INFO leila_gpu::host: 60.0 fps, 16.7 ms/frame (0.1 ms preparing: copies 0.0 ms 0.0 MB; 0.0 ms on the GPU; 0.0 ms copying back 0.0 MB), 19 draws/frame; dropped per frame: 0 without a host pipeline (0 being made), 0 indirect executions; the card about 8% busy";
    const SPREAD: &str = "2026-12-11T01:50:37.563235Z  INFO leila_gpu::host: times between presents over 301 frames: shortest 15.9 ms, median 16.7, 95th percentile 17.0, 99th 17.1, longest 17.3; change from one to the next: median 0.1 ms, 95th percentile 0.7, largest 1.2";

    #[test]
    fn the_layers_two_lines_are_read() {
        let w = rate_line(RATE).unwrap();
        assert_eq!((w.fps, w.ms, w.draws, w.card), (60.0, 16.7, 19, Some(8)));
        assert!(!w.in_world());
        assert_eq!(spread_line(SPREAD), Some((16.7, 17.1, 17.3)));
        assert_eq!(rate_line("the build took 3 ms/frame of nothing"), None);
        // an older layer's line: colour codes, no card figure
        let old = "\u{1b}[2mvictory_gpu::host\u{1b}[0m\u{1b}[2m:\u{1b}[0m 10.5 fps, 95.2 ms/frame (12.5 preparing: copies 8.1 ms 7.9 MB; 0.8 on the GPU), 3479 draws";
        let w = rate_line(&plain(old)).unwrap();
        assert_eq!((w.fps, w.ms, w.draws, w.card), (10.5, 95.2, 3479, None));
    }

    #[test]
    fn a_spread_goes_with_the_line_after_it() {
        let text = format!("{SPREAD}\n{RATE}\nsomething else\n{RATE}\n");
        let all = windows(text.lines().map(str::to_string));
        assert_eq!(all.len(), 2);
        assert_eq!((all[0].median_ms, all[0].p99_ms, all[0].longest_ms), (Some(16.7), Some(17.1), Some(17.3)));
        assert_eq!(all[1].p99_ms, None);
        assert_eq!(all[0].slow_fps().map(|f| f.round()), Some(58.0));
    }

    #[test]
    fn a_session_is_summed_over_its_lines_in_the_world() {
        let now = SystemTime::now();
        let line = |fps: f32, draws: u32, p99: f32| Window { fps, ms: 1000.0 / fps, draws, p99_ms: Some(p99), longest_ms: Some(p99 * 2.0), ..Default::default() };
        // a minute in a menu at the cap, then eleven lines of play
        let mut all: Vec<Window> = (0..12).map(|_| line(60.0, 19, 17.0)).collect();
        assert_eq!(summed(&all, now, Path::new("x"), 0), None);
        all.extend((0..11).map(|i| line(40.0 + i as f32, 3000, 30.0 + i as f32)));
        let s = summed(&all, now, Path::new("x"), 0).unwrap();
        assert_eq!((s.median, s.low, s.high, s.samples), (45.0, 41.0, 49.0, 11));
        assert_eq!(s.slow.map(|f| (f * 10.0).round()), Some(286.0));
        assert_eq!(s.longest_ms, Some(80.0));
        assert_eq!(s.grade(), ("GOOD", 3));
    }

    #[test]
    fn a_cards_logs_are_found_on_both_systems_newest_first() {
        let root = std::env::temp_dir().join(format!("playvice-perf-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let linux = root.join("data").join("cnf-rc").join("logs");
        let windows = root.join("data").join("logs");
        std::fs::create_dir_all(&linux).unwrap();
        std::fs::create_dir_all(&windows).unwrap();
        let world = RATE.replace("19 draws", "2400 draws").replace("60.0 fps", "48.0 fps");
        std::fs::write(linux.join("play-cnf-rc-s-1.log"), format!("{SPREAD}\n{world}\n").repeat(8)).unwrap();
        std::fs::write(linux.join("start-cnf-rc-s.cmd"), "x").unwrap();
        std::fs::write(windows.join("cnf-rc-x-2.log"), format!("{RATE}\n")).unwrap();
        std::fs::write(windows.join("cnf-130-s-3.log"), format!("{RATE}\n")).unwrap();
        std::fs::write(windows.join("setup-cnf-rc-s.log"), "x").unwrap();
        let found = logs(&root, "cnf-rc", &["cnf-rc-s", "cnf-rc-x"]);
        let names: Vec<String> = found.iter().map(|p| p.file_name().unwrap().to_string_lossy().into_owned()).collect();
        assert_eq!(names.len(), 2, "{names:?}");
        assert!(names.contains(&"play-cnf-rc-s-1.log".to_string()) && names.contains(&"cnf-rc-x-2.log".to_string()));
        let s = last_session(&root, "cnf-rc", &["cnf-rc-s", "cnf-rc-x"]).unwrap();
        assert_eq!((s.median, s.samples), (48.0, 8));
        assert_eq!(live(&linux.join("play-cnf-rc-s-1.log")).map(|w| w.fps), Some(48.0));
        let _ = std::fs::remove_dir_all(&root);
    }
}
