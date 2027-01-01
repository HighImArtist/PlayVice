//! What is known about the chosen build and this PC.
use super::*;

impl App {
    pub(super) fn system_pills(&self) -> Vec<(String, egui::Color32)> {
        let mut v = vec![(if self.os == Os::Linux { "LINUX" } else { "WINDOWS" }.to_string(), theme::SUCCESS)];
        let card = match self.gpu.vendor {
            Vendor::Nvidia => theme::NVIDIA,
            Vendor::Amd => theme::AMD,
            Vendor::Other => theme::MUTED,
        };
        v.push((self.gpu.name.to_uppercase(), card));
        if self.os == Os::Linux {
            match &self.proton {
                Some(p) => v.push((p.shown().to_uppercase(), theme::accent())),
                None => v.push(("NO PROTON".into(), theme::WARN)),
            }
        }
        v
    }

    /// The chips on a fork's card: whose it is, which card maker it is made for, and what stands in its way here.
    pub(super) fn chips(&self, l: &layers::Layer, present: bool) -> Vec<(String, egui::Color32)> {
        if installs::is(l.id) {
            let mut v = vec![("YOUR INSTALL".to_string(), theme::accent()), ("USED WHERE IT STANDS".to_string(), theme::MUTED)];
            if !present {
                v.push(("NOT FOUND".into(), theme::WARN));
            }
            return v;
        }
        let own = self.forks.iter().any(|f| f.own && f.id == l.id);
        let mut v = vec![if own { ("YOURS".to_string(), theme::SUCCESS) } else { ("STOCK".to_string(), theme::accent()) }];
        match l.made_for {
            Some(Vendor::Nvidia) => v.push(("NVIDIA".into(), theme::NVIDIA)),
            Some(Vendor::Amd) => v.push(("AMD".into(), theme::AMD)),
            _ => v.push(("ANY CARD".into(), theme::MUTED)),
        }
        if !present && self.buildable() {
            v.push((
                if layers::ready(l.id) { "DOWNLOADS ON FIRST PLAY" } else { "BUILDS ON FIRST PLAY" }.into(),
                theme::accent(),
            ));
        } else if !present {
            v.push(("NOT IN PACKAGE".into(), theme::WARN));
        } else if l.made_for.is_some_and(|m| m != self.gpu.vendor && self.gpu.vendor != Vendor::Other) {
            v.push(("NOT YOUR CARD".into(), theme::WARN));
        }
        v
    }

    /// The cards the Library shows, in its order: those of this system, the ones made for another card than this
    /// PC's last.
    pub(super) fn listed(&self) -> Vec<layers::Layer> {
        let other_card = |l: &layers::Layer| l.made_for.is_some_and(|m| m != self.gpu.vendor && self.gpu.vendor != Vendor::Other);
        let mut v: Vec<layers::Layer> = self
            .layers
            .iter()
            .filter(|l| installs::is(l.id) || if self.os == Os::Linux { l.linux } else { l.windows })
            .cloned()
            .collect();
        // the player's own installs first: they are ready
        v.sort_by_key(|l| (!installs::is(l.id), other_card(l)));
        v
    }

    /// The data folder the chosen card writes to (two consoles of one card share it): its name and its place.
    pub(super) fn shared_name(&self) -> String {
        self.folder_of(&self.choice)
    }

    pub(super) fn card_data(&self) -> PathBuf {
        self.data_of(&self.choice)
    }

    /// The name of the data folder a card writes to: an install's own name, or the folder in data/.
    pub(super) fn folder_of(&self, id: &str) -> String {
        match installs::of(&self.installs, id) {
            Some(a) => a.stem.clone(),
            None => run::shared_data(id).unwrap_or(id).to_string(),
        }
    }

    /// Where a card keeps what it writes (its `data` and `cache` are in it): the folder in data/, or for an install
    /// of the player's own that install's folder.
    pub(super) fn data_of(&self, id: &str) -> PathBuf {
        match installs::of(&self.installs, id) {
            Some(a) => a.root.clone(),
            None => self.root.join("data").join(self.folder_of(id)),
        }
    }

    /// Where an import puts the saves it replaces. Never inside an install of the player's own.
    pub(super) fn save_backups(&self) -> PathBuf {
        match installs::of(&self.installs, &self.choice) {
            Some(a) => self.root.join("data").join(&a.stem).join("save-backups"),
            None => self.card_data().join("save-backups"),
        }
    }

    /// The cards that write to the chosen card's data folder (its two consoles).
    pub(super) fn card_ids(&self) -> Vec<&'static str> {
        let folder = self.shared_name();
        self.layers.iter().filter(|l| self.folder_of(l.id) == folder).map(|l| l.id).collect()
    }

    /// While something runs: the newest line of its log, once a second.
    pub(super) fn refresh_live(&mut self, busy: bool) {
        if !busy {
            self.live = None;
            return;
        }
        if self.live_at.is_some_and(|t| t.elapsed() < Duration::from_secs(1)) {
            return;
        }
        self.live_at = Some(std::time::Instant::now());
        self.live = perf::logs(&self.root, &self.shared_name(), &self.card_ids()).first().and_then(|l| perf::live(l));
    }

    /// The chosen card's last session that says enough. Its logs are read beside the window's work, again every
    /// half minute while something asks: what is given is what was found last.
    pub(super) fn last_session(&self) -> Option<perf::Session> {
        let key = self.shared_name();
        let mut seen = self.session.lock().unwrap();
        if seen.key != key || seen.at.is_none_or(|t| t.elapsed() > Duration::from_secs(30)) {
            if seen.key != key {
                seen.value = None;
            }
            seen.key = key.clone();
            seen.at = Some(std::time::Instant::now());
            if self.shot.is_some() {
                seen.value = perf::last_session(&self.root, &key, &self.card_ids());
            } else {
                let (root, ids, shared) = (self.root.clone(), self.card_ids(), self.session.clone());
                std::thread::spawn(move || {
                    let found = perf::last_session(&root, &key, &ids);
                    let mut seen = shared.lock().unwrap();
                    if seen.key == key {
                        seen.value = found;
                    }
                });
            }
        }
        seen.value.clone()
    }

    /// Opens the check of this PC, with what is true now.
    pub(super) fn open_check(&mut self) {
        self.free_gib = system::free_gib(&self.root);
        self.have_at = None;
        (self.checking, self.check_at) = (true, self.clock);
    }

    /// Goes to a page (and a section of the settings): its parts come in from now.
    pub(super) fn go(&mut self, page: theme::Nav, tab: Option<usize>) {
        if self.page != page || tab.is_some_and(|t| t != self.tab) {
            self.shown_at = self.clock;
        }
        self.page = page;
        if let Some(t) = tab {
            self.tab = t;
        }
        self.confirm = None;
    }

    /// What this PC has of what a start needs: for each thing whether it is good, worth knowing or in the way,
    /// its name, and what was found.
    pub(super) fn checks(&self, found: bool) -> Vec<(theme::Tone, &'static str, String)> {
        use theme::Tone::{Bad, Good, Warn};
        let mut v = Vec::new();
        let card = &self.gpu.name;
        v.push(match (self.gpu.vendor, self.gpu.mem_mib) {
            (Vendor::Other, _) => (Warn, "Graphics card", format!("{card}: not an NVIDIA or an AMD card. LarpCity is made for those two and may not start on this one.")),
            (_, Some(m)) if m < 7000 => (Warn, "Graphics card", format!("{card}, {:.0} GB of video memory: little for this game. Use the Series S profile and, if it still stutters, Weak graphics card (Settings, Game).", m as f64 / 1024.0)),
            (_, Some(m)) => (Good, "Graphics card", format!("{card}, {:.0} GB of video memory.", m as f64 / 1024.0)),
            (_, None) => (Good, "Graphics card", format!("{card}.")),
        });
        if let Some(kib) = self.ram_kib {
            let gb = (kib as f64 / (1024.0 * 1024.0)).ceil() as u64;
            let gb = gb + gb % 2;
            v.push(if gb < 16 {
                (Warn, "Memory", format!("{gb} GB: the game wants 16 GB or more. Expect long loads and stutter."))
            } else {
                (Good, "Memory", format!("{gb} GB."))
            });
        }
        v.push((
            Good,
            "Processor",
            format!(
                "{}: {} cores, {} threads.",
                if self.cpu.name.is_empty() { "Found" } else { &self.cpu.name },
                self.cpu.cores.len(),
                self.cpu.threads()
            ),
        ));
        v.push(if found {
            (Good, "Game folder", format!("{} found in {}.", layers::GAME_EXE, self.game_text.trim()))
        } else {
            (
                Bad,
                "Game folder",
                format!(
                    "Not picked yet: the folder of your own copy of the game, with {} in it (Settings, Game).",
                    layers::GAME_EXE
                ),
            )
        });
        match self.layers.iter().find(|l| l.id == self.choice) {
            None => v.push((Bad, "Build", "None chosen: pick one in the Library.".to_string())),
            Some(l) if self.has(l) => {
                let other = l.made_for.is_some_and(|m| m != self.gpu.vendor && self.gpu.vendor != Vendor::Other);
                v.push(if other {
                    (Warn, "Build", format!("{} is on this PC, but it is made for another maker's graphics card.", l.label))
                } else {
                    (Good, "Build", format!("{} is on this PC and ready.", l.label))
                });
            }
            Some(l) if installs::is(l.id) => {
                v.push((Bad, "Build", format!("{} is not where it was: {}. Was the install moved or removed?", l.label, l.file)))
            }
            Some(l) if self.buildable() => v.push((
                Warn,
                "Build",
                if layers::ready(l.id) {
                    format!("{} is not here yet: the first Play downloads it from its makers and checks it, once.", l.label)
                } else {
                    format!("{} is not built yet: the first Play builds it on this PC, once. That takes a while.", l.label)
                },
            )),
            Some(l) => {
                v.push((Bad, "Build", format!("{} is not in this package, and the scripts that build it are missing.", l.label)))
            }
        }
        if self.os == Os::Linux {
            v.push(match &self.proton {
                Some(p) => (Good, "Proton", format!("{} found.", p.shown())),
                None => (Bad, "Proton", "Not found: install Proton Experimental in Steam (Library, then Tools).".to_string()),
            });
            v.push(if self.have_gamescope {
                (Good, "gamescope", "Installed: the game gets a window of its own.".to_string())
            } else {
                (Warn, "gamescope", "Not installed: the game runs without its own window manager. It still starts.".to_string())
            });
            v.push(if self.have_bwrap {
                (
                    Good,
                    "Sandbox",
                    "bubblewrap is installed: the game can run closed off from the network and your home folder.".to_string(),
                )
            } else {
                (Warn, "Sandbox", "bubblewrap is not installed: games run without the sandbox.".to_string())
            });
        } else {
            v.push(if self.vc_runtime {
                (Good, "Visual C++ runtime", "Installed.".to_string())
            } else {
                (
                    Bad,
                    "Visual C++ runtime",
                    "Not installed: get Microsoft's Visual C++ Redistributable (x64) from https://aka.ms/vc14/vc_redist.x64.exe"
                        .to_string(),
                )
            });
        }
        if let Some(None) = self.heap() {
            v.push((Warn, "NVIDIA shader heap", "Not set by PlayVice yet. Without it the game can crash after the loading screen: Settings, Game, NVIDIA has the button. Set it in the game's F10 menu already? Then this is fine.".to_string()));
        }
        if let Some(gb) = self.free_gib {
            let place = self.root.display();
            v.push(if gb < 30 {
                (
                    Warn,
                    "Free space",
                    format!("{gb} GB free where PlayVice is ({place}): a build with its shader caches wants about 30 GB."),
                )
            } else {
                (Good, "Free space", format!("{gb} GB free where PlayVice is ({place})."))
            });
        }
        let said = self.shared.lock().unwrap().update_note.clone();
        v.push(match (&self.update_from, said) {
            (None, _) => (Warn, "Updates", "No update address is set: this PlayVice stays as it is.".to_string()),
            (Some(_), Some(note)) if note.starts_with("Not ") || note.contains("could not") || note.contains("failed") => {
                (Warn, "Updates", note)
            }
            (Some(_), Some(note)) => (Good, "Updates", note),
            (Some(from), None) => (Good, "Updates", format!("A start looks for a newer PlayVice at {from}.")),
        });
        v
    }

    /// The chosen card's settings file is read when the card changes, when larp's menu wrote it and, while there is
    /// none yet, once a second.
    pub(super) fn refresh_ini(&mut self) {
        let shared = self.shared_name();
        let due = self.ini_at.is_none_or(|t| t.elapsed() > Duration::from_secs(1));
        if shared == self.ini_for && !due {
            return;
        }
        self.ini_at = Some(std::time::Instant::now());
        // (a LarpCity that showed its older one's file has its own after its first start)
        let moved =
            self.ini.as_ref().is_some_and(|f| !f.path.starts_with(self.card_data()) && self.card_data().join("data").exists());
        if shared != self.ini_for || moved || self.ini.as_ref().is_none_or(|f| f.stale()) {
            self.ini = if layers::larp_like(&self.choice) { self.card_settings() } else { None };
            self.ini_for = shared;
        }
    }

    /// The chosen card's settings file, or its build's options where there is none yet. LarpCity before its first start
    /// shows the older LarpCity's, which it is about to get.
    fn card_settings(&self) -> Option<larpini::File> {
        let data = self.card_data();
        let list = match installs::of(&self.installs, &self.choice) {
            Some(a) => {
                let line = if a.kind == installs::Kind::Leila { &crate::leila::LEILA } else { &crate::leila::LARPCITY };
                larpini::list(line.key).map(|text| larpini::List { text, exact: false })
            }
            None => crate::leila::of(&self.choice).and_then(|l| {
                let newest = crate::leila::follows(&self.newest, &self.choice).map(|(_, r)| r);
                l.options(&self.root, newest)
            }),
        };
        let from = layers::to_be_seeded(&self.root, &self.choice, &data).unwrap_or(data);
        larpini::File::load_with(&saves::title_dir(&from).join("settings.ini"), list)
    }

    /// Before the chosen card's settings file is written: LarpCity's first data folder comes before PlayVice's file in it.
    pub(super) fn own_settings(&mut self) -> Result<(), String> {
        let data = self.card_data();
        if let Some(from) = layers::to_be_seeded(&self.root, &self.choice, &data) {
            layers::seed_data(&from.join("data"), &data).map_err(|e| format!("{}: {e}", data.display()))?;
            self.ini = self.card_settings();
        }
        Ok(())
    }

    /// A pick of the settings page or the quick settings: one line of the card's settings file.
    pub(super) fn set_opt(&mut self, key: &str, value: &str) {
        if let Err(e) = self.own_settings() {
            self.shared.lock().unwrap().status = format!("Not saved. {e}");
            return;
        }
        if let Some(Err(e)) = self.ini.as_mut().map(|f| f.set(key, value)) {
            self.shared.lock().unwrap().status = format!("Not saved. {e}");
        }
    }
}
