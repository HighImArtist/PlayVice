//! Where PlayVice keeps its files, and how much room there is.
use super::*;

impl App {
    /// Where sources are downloaded to and the game programs built: the folder chosen in Settings, else the build
    /// scripts' own (PLAY_WORK, or play-build in the user's cache folder).
    pub(super) fn work_dir(&self) -> Option<PathBuf> {
        self.work
            .clone()
            .or_else(layers::work_named)
            .or_else(|| Some(layers::work_for(&self.root, layers::work_usual(), &system::same_drive)))
    }

    /// What earlier builds left in the scripts' usual place on the system drive, when builds go elsewhere now: not
    /// used any more.
    pub(super) fn old_work(&self) -> Option<PathBuf> {
        let usual = layers::work_usual()?;
        (Some(&usual) != self.work_dir().as_ref() && std::fs::read_dir(&usual).is_ok_and(|mut d| d.next().is_some()))
            .then_some(usual)
    }

    /// The programs of cards PlayVice no longer has (an older LarpCity), and what was built for them.
    pub(super) fn leftovers(&self) -> Vec<PathBuf> {
        layers::leftovers(&self.root, self.work_dir().as_deref(), &self.layers)
    }

    /// Settings, Game, STORAGE: deletes folders nothing uses any more: that one (sources, downloads and build output;
    /// every build can be made again), or the leftovers. Beside the window's work.
    pub(super) fn delete_old(&mut self, old: Vec<PathBuf>, name: String) {
        if old.is_empty() {
            return;
        }
        {
            let mut s = self.shared.lock().unwrap();
            s.busy = true;
            s.stop = false;
            s.tail = false;
            s.log = None;
            s.status = format!("Deleting {name}...");
        }
        let (shared, space) = (self.shared.clone(), self.space.clone());
        std::thread::spawn(move || {
            let done = old.iter().try_for_each(|d| store::remove_tree(d));
            *space.lock().unwrap() = Space::default();
            let mut s = shared.lock().unwrap();
            s.busy = false;
            s.status = match done {
                Ok(()) => format!("Deleted: {name}."),
                Err(e) => format!("Not all of {name} could be deleted: {e}"),
            };
        });
    }

    /// Settings, Game, DOWNLOADS: another folder for what is downloaded and built from now on (None: the usual
    /// one again). What the folder before holds stays there: nothing is moved or deleted.
    pub(super) fn set_work(&mut self, picked: Option<&Path>) {
        let before = self.work_dir();
        let new = picked.map(layers::work_in);
        if let Some(dir) = &new {
            // it has to take files: tried now, not in the middle of a build
            let probe = dir.join("playvice-write-test.tmp");
            let made = std::fs::create_dir_all(dir).and_then(|_| std::fs::write(&probe, b"x"));
            let _ = std::fs::remove_file(&probe);
            if let Err(e) = made {
                self.shared.lock().unwrap().status = format!("Not changed: PlayVice cannot write in {} ({e}).", dir.display());
                return;
            }
        }
        self.cfg.set("work", &new.as_ref().map(|d| d.display().to_string()).unwrap_or_default());
        self.work = new;
        let now = self.work_dir().map(|d| d.display().to_string()).unwrap_or_default();
        let left =
            before.filter(|b| Some(b) != self.work_dir().as_ref() && std::fs::read_dir(b).is_ok_and(|mut d| d.next().is_some()));
        self.shared.lock().unwrap().status = match left {
            Some(old) => format!(
                "Downloads and builds go to {now} from now on. What was downloaded before stays in {}: the builds you have keep working, and that folder is yours to delete for its space.",
                old.display()
            ),
            None => format!("Downloads and builds go to {now} from now on."),
        };
    }

    /// The sizes Settings shows, asked beside the window's work and again every ten seconds while they are shown.
    pub(super) fn space(&self) -> Space {
        let mut seen = self.space.lock().unwrap();
        if seen.at.is_none_or(|t| t.elapsed() > Duration::from_secs(10)) {
            seen.at = Some(std::time::Instant::now());
            let (root, work, shared) = (self.root.clone(), self.work_dir(), self.space.clone());
            // the size of what earlier builds left is a long walk: asked once
            let old = if seen.old.is_none() { self.old_work() } else { None };
            let folders: std::collections::BTreeSet<String> = self
                .layers
                .iter()
                .filter(|l| layers::larp_like(l.id) && !installs::is(l.id))
                .map(|l| self.folder_of(l.id))
                .collect();
            let cards: Vec<(String, String, Vec<&'static str>)> =
                folders.into_iter().map(|f| (f.clone(), self.data_label(&f), self.ids_in(&f))).collect();
            let ask = move || {
                if let Some(bytes) = old.map(|o| store::measure(&o).map(|s| s.bytes).unwrap_or(0)) {
                    shared.lock().unwrap().old = Some(bytes);
                }
                let free = |dir: &Path| dir.ancestors().find(|a| a.exists()).and_then(system::free_gib);
                let (files, root_free, work_free) = (store::size(&root).bytes, free(&root), work.as_deref().and_then(free));
                let mut kept: Vec<shaders::Kept> = cards
                    .into_iter()
                    .map(|(folder, label, ids)| shaders::Kept {
                        bytes: shaders::size(&shaders::places(&root, &folder, &ids)),
                        folder,
                        label,
                    })
                    .filter(|k| k.bytes >= 1 << 20)
                    .collect();
                kept.sort_by_key(|k| std::cmp::Reverse(k.bytes));
                let mut seen = shared.lock().unwrap();
                (seen.files, seen.root_free, seen.work_free, seen.shaders) = (Some(files), root_free, work_free, kept);
            };
            if self.shot.is_some() {
                drop(seen);
                ask();
                return self.space.lock().unwrap().clone();
            }
            std::thread::spawn(ask);
        }
        seen.clone()
    }

    /// Settings, Game, STORAGE, MOVE: all of PlayVice's own files go to another folder (None: back to the first
    /// place), and the program starts again there. Beside the window's work; the line at the bottom says how far it is.
    pub(super) fn move_store(&mut self, picked: Option<&Path>) {
        let say = |text: String| self.shared.lock().unwrap().status = text;
        if self.root_fixed {
            return say("PlayVice's folder is named by PLAY_ROOT here: change that instead.".into());
        }
        if let Some(unit) = run::other_game_running() {
            return say(format!("A game or test run is going ({unit}). Close it first: its files cannot move while it runs."));
        }
        let dest = picked.map(store::dest_in).unwrap_or_else(|| self.base.clone());
        if let Err(e) = store::check(&self.root, &dest, self.os == Os::Linux, &|d| {
            d.ancestors().find(|a| a.exists()).and_then(system::free_gib).map(|g| g << 30)
        }) {
            return say(format!("Not moved. {e}"));
        }
        {
            let mut s = self.shared.lock().unwrap();
            s.busy = true;
            s.stop = false;
            s.tail = false;
            s.log = None;
            s.status = format!("Moving PlayVice's files to {}...", dest.display());
        }
        let (base, root, shared) = (self.base.clone(), self.root.clone(), self.shared.clone());
        std::thread::spawn(move || {
            if cfg!(windows) {
                mods::unlink_all(&root);
            }
            let total = store::size(&root).bytes;
            let done = Arc::new(std::sync::atomic::AtomicU64::new(0));
            let mover = {
                let (base, root, dest, done) = (base.clone(), root.clone(), dest.clone(), done.clone());
                std::thread::spawn(move || store::move_all(&base, &root, &dest, &done))
            };
            let gib = |b: u64| b as f64 / (1u64 << 30) as f64;
            while !mover.is_finished() {
                let copied = done.load(std::sync::atomic::Ordering::Relaxed);
                if copied > 0 {
                    shared.lock().unwrap().status = format!(
                        "Moving PlayVice's files to {}: {:.1} of {:.1} GB. Leave PlayVice open until it is done.",
                        dest.display(),
                        gib(copied),
                        gib(total)
                    );
                }
                std::thread::sleep(Duration::from_millis(300));
            }
            let result = mover.join().unwrap_or_else(|_| Err("the move stopped on an error of PlayVice's own".into()));
            let mut s = shared.lock().unwrap();
            s.busy = false;
            match result {
                Ok(note) => {
                    s.status = format!(
                        "PlayVice's files are in {} now.{}",
                        dest.display(),
                        note.map(|n| format!(" {n}")).unwrap_or_default()
                    );
                    s.relaunch = true;
                }
                Err(e) => s.status = format!("Not moved: everything is where it was. {e}"),
            }
        });
    }
}
