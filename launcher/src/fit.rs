//! How much of this PC a start takes: the processor threads a game gets and the parallel jobs of a build. On
//! "automatic" PlayVice fits them to the processor, the memory and the card it found; "by hand" they are what the
//! window's THIS PC box says. Kept in data/play.cfg as fit, cores, core_threads and build_threads.

use crate::system::Cpu;

#[derive(Clone, Debug, PartialEq)]
pub struct Fit {
    pub auto: bool,
    /// By hand: the cores a game gets (the fastest first), and whether it gets every thread of each or one.
    pub cores: usize,
    pub every_thread: bool,
    /// By hand: the compiler's parallel jobs in a build.
    pub build_threads: usize,
}

/// What a start is given.
#[derive(Clone, Debug, PartialEq)]
pub struct Share {
    /// The processors a game is held to (the system's numbers). None: all of them, and nothing is set.
    pub cpus: Option<Vec<usize>>,
    /// How many threads that is.
    pub game_threads: usize,
    pub build_jobs: usize,
    /// LarpCity's --stream-budget in megabytes. None: LarpCity's own (since v1.3.0 it lowers the budget by itself on
    /// a card with less than 10 GB).
    pub stream_budget: Option<u32>,
}

/// A build on automatic: every thread but two (the PC stays usable), and no more jobs than one for every 3 GB of
/// memory (a rule of thumb for the Rust compiler on these sources, not a measurement).
pub fn auto_jobs(threads: usize, ram_kib: Option<u64>) -> usize {
    let by_threads = threads.saturating_sub(2).max(1);
    let by_memory = ram_kib.map_or(usize::MAX, |k| (k / (3 * 1024 * 1024)) as usize).max(1);
    by_threads.min(by_memory)
}

impl Fit {
    /// From data/play.cfg (`get` gives a key's value), held to what this PC has.
    pub fn load<'a>(get: impl Fn(&str) -> Option<&'a str>, cpu: &Cpu, ram_kib: Option<u64>) -> Fit {
        let number = |k: &str| get(k).and_then(|v| v.trim().parse::<usize>().ok());
        let (cores, threads) = (cpu.cores.len().max(1), cpu.threads().max(1));
        Fit {
            auto: get("fit") != Some("hand"),
            cores: number("cores").unwrap_or(cores).clamp(1, cores),
            every_thread: get("core_threads") != Some("one"),
            build_threads: number("build_threads").unwrap_or_else(|| auto_jobs(threads, ram_kib)).clamp(1, threads),
        }
    }

    /// As data/play.cfg keeps it.
    pub fn save(&self) -> [(&'static str, String); 4] {
        [
            ("fit", if self.auto { "auto" } else { "hand" }.to_string()),
            ("cores", self.cores.to_string()),
            ("core_threads", if self.every_thread { "all" } else { "one" }.to_string()),
            ("build_threads", self.build_threads.to_string()),
        ]
    }

    /// `budget`: cnf_stream_budget= of data/play.cfg, the only stream budget PlayVice names. Without it LarpCity
    /// takes its own (until 1.0.16 automatic named 2000 MB on a card with 8 GB or less, under what LarpCity takes).
    pub fn share(&self, cpu: &Cpu, ram_kib: Option<u64>, budget: Option<u32>) -> Share {
        let threads = cpu.threads().max(1);
        if self.auto {
            return Share { cpus: None, game_threads: threads, build_jobs: auto_jobs(threads, ram_kib), stream_budget: budget };
        }
        let picked = cpu.pick(self.cores, self.every_thread);
        let game_threads = picked.len().max(1);
        Share {
            // every processor: the same as not holding it at all
            cpus: (picked.len() < threads && !picked.is_empty()).then_some(picked),
            game_threads,
            build_jobs: self.build_threads.clamp(1, threads),
            stream_budget: budget,
        }
    }
}

/// Processor numbers as "0-3,6,8-9" (taskset's way, and shorter to read).
pub fn ranges(cpus: &[usize]) -> String {
    let mut out: Vec<String> = Vec::new();
    let mut i = 0;
    while i < cpus.len() {
        let mut j = i;
        while j + 1 < cpus.len() && cpus[j + 1] == cpus[j] + 1 {
            j += 1;
        }
        out.push(if j == i { cpus[i].to_string() } else { format!("{}-{}", cpus[i], cpus[j]) });
        i = j + 1;
    }
    out.join(",")
}

/// Processor numbers as Proton's WINE_CPU_TOPOLOGY takes them: "4:0,1,2,3" (how many, then each).
pub fn wine_topology(cpus: &[usize]) -> String {
    format!("{}:{}", cpus.len(), cpus.iter().map(usize::to_string).collect::<Vec<_>>().join(","))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Six cores of two threads, numbered as a six-core Intel processor under Linux: core n has threads 2n and 2n+1.
    fn six() -> Cpu {
        Cpu { name: "test".into(), cores: (0..6).map(|n| vec![2 * n, 2 * n + 1]).collect() }
    }
    const GB: u64 = 1024 * 1024;

    #[test]
    fn automatic_holds_nothing_and_fits_the_build_to_threads_and_memory() {
        let fit = Fit::load(|_| None, &six(), Some(32 * GB));
        assert!(fit.auto);
        let s = fit.share(&six(), Some(32 * GB), None);
        assert_eq!(s, Share { cpus: None, game_threads: 12, build_jobs: 10, stream_budget: None });
        // little memory: one job for every 3 GB; one thread: still one job
        assert_eq!(auto_jobs(16, Some(16 * GB)), 5);
        assert_eq!(auto_jobs(1, Some(64 * GB)), 1);
        assert_eq!(auto_jobs(8, None), 6);
        assert_eq!(auto_jobs(8, Some(2 * GB)), 1);
    }

    #[test]
    fn a_stream_budget_is_only_the_one_the_file_names() {
        let fit = Fit::load(|_| None, &six(), None);
        // none of PlayVice's own, on any card: LarpCity takes its own
        assert_eq!(fit.share(&six(), None, None).stream_budget, None);
        assert_eq!(fit.share(&six(), None, Some(3000)).stream_budget, Some(3000));
        let hand = Fit { auto: false, ..fit };
        assert_eq!(hand.share(&six(), None, None).stream_budget, None);
        assert_eq!(hand.share(&six(), None, Some(2500)).stream_budget, Some(2500));
    }

    #[test]
    fn by_hand_holds_the_game_to_the_chosen_cores() {
        let cfg = |k: &str| match k {
            "fit" => Some("hand"),
            "cores" => Some("4"),
            "core_threads" => Some("one"),
            "build_threads" => Some("3"),
            _ => None,
        };
        let fit = Fit::load(cfg, &six(), Some(32 * GB));
        assert_eq!(fit, Fit { auto: false, cores: 4, every_thread: false, build_threads: 3 });
        let s = fit.share(&six(), Some(32 * GB), None);
        assert_eq!(s.cpus, Some(vec![0, 2, 4, 6]));
        assert_eq!((s.game_threads, s.build_jobs), (4, 3));
        // every core with every thread is the whole processor: nothing is held
        let all = Fit { auto: false, cores: 6, every_thread: true, build_threads: 99 };
        let s = all.share(&six(), None, None);
        assert_eq!((s.cpus, s.game_threads, s.build_jobs), (None, 12, 12));
        // more cores than the PC has (a play.cfg from another PC) is all of them
        assert_eq!(Fit::load(|k| (k == "cores").then_some("64"), &six(), None).cores, 6);
        assert_eq!(fit.save()[2], ("core_threads", "one".to_string()));
    }

    #[test]
    fn processor_lists_are_written_both_ways() {
        assert_eq!(ranges(&[0, 1, 2, 3, 6, 8, 9]), "0-3,6,8-9");
        assert_eq!(ranges(&[0, 2, 4]), "0,2,4");
        assert_eq!(ranges(&[]), "");
        assert_eq!(wine_topology(&[0, 2, 4, 6]), "4:0,2,4,6");
    }
}
