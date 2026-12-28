//! The builds in the library: finding, adding, forgetting and updating them.
use super::*;

impl App {
    /// The cards that write to a data folder (its consoles).
    pub(super) fn ids_in(&self, folder: &str) -> Vec<&'static str> {
        self.layers.iter().filter(|l| !installs::is(l.id) && self.folder_of(l.id) == folder).map(|l| l.id).collect()
    }

    /// COPY LOG: what somebody who helps needs, in one text (help.rs).
    pub(super) fn help_text(&self, status: &str) -> String {
        let card = self.layers.iter().find(|l| l.id == self.choice);
        let mut facts = vec![
            format!("PlayVice {} on {}", update::VERSION, if self.os == Os::Linux { "Linux" } else { "Windows" }),
            self.pc_line(),
            card.map(|l| format!("Chosen: {} ({})", l.label, if self.has(l) { "built" } else { "not built" }))
                .unwrap_or_else(|| "Chosen: no card".into()),
            format!("Status: {status}"),
        ];
        if let Some(p) = &self.proton {
            facts.push(format!("Proton: {}", p.shown()));
        }
        if let Some(gb) = system::free_gib(&self.root) {
            facts.push(format!("Free space: {gb} GB"));
        }
        if let Some(list) = self.tools.lock().unwrap().as_ref() {
            facts.push(
                list.iter()
                    .map(|(t, there)| format!("{}: {}", t.name, if *there { "yes" } else { "no" }))
                    .collect::<Vec<_>>()
                    .join(", "),
            );
        }
        help::text(&facts, help::newest_log(&self.root).as_deref(), &help::names())
    }

    /// The window's start: what an earlier update left is removed, and the update address is looked at, beside the
    /// window's work. A newer PlayVice is put in this one's place and runs from the next start.
    pub(super) fn start_update(&self) {
        let (Some(exe), false) = (self.exe.clone(), self.shot.is_some()) else {
            return;
        };
        update::clean(&exe);
        let Some(from) = self.update_from.clone() else {
            return;
        };
        let shared = self.shared.clone();
        let scratch = self.root.join("data").join("update");
        std::thread::spawn(move || match update::run(&from, &exe, &scratch) {
            Ok(Some(version)) => {
                let mut s = shared.lock().unwrap();
                if !s.busy {
                    s.status =
                        format!("PlayVice {version} is installed: it runs from the next start (Settings, About has Restart).");
                }
                s.update_note = Some(format!("PlayVice {version} was fetched at this start."));
                s.updated = Some(version);
            }
            Ok(None) => shared.lock().unwrap().update_note = Some("Looked at this start: this is the newest.".into()),
            Err(e) => shared.lock().unwrap().update_note = Some(format!("The last look failed: {e}.")),
        });
    }

    /// The window's start, beside its work: the usual places of this PC are searched for LarpCity and Leila installs
    /// (installs.rs). The window takes what was found.
    pub(super) fn start_search(&self) {
        // PLAY_SHOT_SEARCH, with PLAY_SHOT: the search runs for the picture too
        if self.shot.is_some() && std::env::var_os("PLAY_SHOT_SEARCH").is_none() {
            return;
        }
        let (root, os, shared) = (self.root.clone(), self.os, self.shared.clone());
        std::thread::spawn(move || {
            let found = installs::search(os, &root, own_place());
            shared.lock().unwrap().found = Some(found);
        });
    }

    /// What the start's search found: kept for the saves and pipelines in it, and on Windows put in the Library,
    /// once (one the player took out stays out).
    pub(super) fn take_found(&mut self, (found, others): (Vec<installs::Install>, Vec<PathBuf>)) {
        (self.found, self.others) = (found, others);
        if !self.takes_installs() || self.shot.is_some() {
            return;
        }
        let added = installs::take_in(&self.root, &self.found, &self.installs);
        if !added.is_empty() {
            self.reload_layers();
            let mut s = self.shared.lock().unwrap();
            if !s.busy {
                s.status = format!(
                    "Found on this PC and put in your Library: {}.",
                    added.iter().map(|d| d.display().to_string()).collect::<Vec<_>>().join(", ")
                );
            }
        }
    }

    /// The window's start, beside its work: larp's repository is asked for its releases. One that came after the
    /// cards PlayVice has is kept in data/larp-releases.txt and gets a card (the window puts it in the Library).
    pub(super) fn start_release_check(&self) {
        if self.shot.is_some() {
            return;
        }
        let (root, os, card, shared) = (self.root.clone(), self.os, self.gpu.vendor, self.shared.clone());
        let before: Vec<String> = self.releases.iter().map(|r| r.tag.clone()).collect();
        let forks_before = [self.leila.as_ref().map(|r| r.tag.clone()), self.vodka.as_ref().map(|r| r.tag.clone())];
        std::thread::spawn(move || {
            let flavor = larp::Flavor::of(os, card);
            let found = larp::check(flavor, &larp::load(&root, flavor));
            let forks_found: Vec<_> = leila::LINES.iter().map(|fork| fork.check()).collect();
            let mut s = shared.lock().unwrap();
            // Leila, Vodka: a release after the engine that is here is offered at the card's next Play
            for ((fork, found), before) in leila::LINES.iter().zip(forks_found).zip(forks_before) {
                let name = fork.name;
                let said = match found {
                    Err(e) => format!("The last look failed: {e}."),
                    Ok(found) => {
                        fork.remember(&root, &found);
                        match fork.newest(&root) {
                            Some(r) if before.as_deref() != Some(r.tag.as_str()) => {
                                s.release_found = true;
                                if !s.busy {
                                    s.status = format!(
                                        "New from {name}: {}. Play on its card asks whether you want it.",
                                        r.version.text()
                                    );
                                }
                                format!(
                                    "Found at this start: {name} {} ({}). Play on {name}'s card asks whether to update.",
                                    r.version.text(),
                                    r.tag
                                )
                            }
                            Some(r) => format!("Looked at this start: {name} {} ({}) is the newest.", r.version.text(), r.tag),
                            None => format!("Looked at this start: nothing newer than {name} {}.", fork.base.text()),
                        }
                    }
                };
                s.fork_notes.retain(|(key, _)| *key != fork.key);
                s.fork_notes.push((fork.key, said));
            }
            match found {
                Err(e) => s.release_note = Some(format!("The last look failed: {e}.")),
                Ok(found) => {
                    larp::remember(&root, flavor, &found);
                    let now = releases_shown(&root, os, card);
                    match now.first() {
                        Some(r) if !before.contains(&r.tag) => {
                            s.release_note = Some(format!(
                                "Found at this start: LarpCity {} ({}). It has a card in the Library.",
                                r.version.text(),
                                r.tag
                            ));
                            s.release_found = true;
                            if !s.busy && !s.status.starts_with("New from ") {
                                s.status = format!(
                                    "New from larp: LarpCity {}. It is in your Library and builds on its first Play.",
                                    r.version.text()
                                );
                            }
                        }
                        Some(r) => {
                            s.release_note = Some(format!(
                                "Looked at this start: LarpCity {} ({}) is the newest, and it has a card.",
                                r.version.text(),
                                r.tag
                            ))
                        }
                        None => s.release_note = Some("Looked at this start: nothing newer than the cards PlayVice has.".into()),
                    }
                }
            }
        });
    }

    /// Starts the program again (after an update) and ends this one.
    pub(super) fn restart(&self) {
        if let Some(exe) = &self.exe {
            // the new one takes this one's place as the only PlayVice
            single::leave();
            if std::process::Command::new(exe).env_remove("PLAY_SAID").spawn().is_ok() {
                std::process::exit(0);
            }
        }
    }

    pub(super) fn present(&self, l: &layers::Layer) -> bool {
        // Leila: PlayVice's own build of its engine, or the engine of a Leila that is installed already
        if leila::is(l.id) {
            return leila::bin(&self.root, &self.installs).is_some();
        }
        self.root.join("layers").join(l.file_on(self.os, self.gpu.vendor)).is_file()
    }

    /// The same for the window, from the list kept in `have`.
    pub(super) fn has(&self, l: &layers::Layer) -> bool {
        self.have.get(l.id).copied().unwrap_or_else(|| self.present(l))
    }

    /// A layer that is not in the package can be built here: with the repository known.
    pub(super) fn buildable(&self) -> bool {
        self.source.is_some()
    }

    /// This card can be built here. An install of the player's own is never built: it is there or it is not.
    pub(super) fn can_build(&self, l: &layers::Layer) -> bool {
        self.buildable() && !installs::is(l.id)
    }

    /// Installs a player already has are taken in on Windows (and shown in a design picture).
    pub(super) fn takes_installs(&self) -> bool {
        self.os == Os::Windows || self.shot.is_some()
    }

    /// The cards again, after a list changed.
    pub(super) fn reload_layers(&mut self) {
        (self.layers, self.forks) = layers::all(&self.root, self.source.as_deref());
        self.installs = installs::all(&self.root, self.os, self.shot.is_some());
        self.layers.extend(installs::cards(&self.installs));
        self.releases = releases_shown(&self.root, self.os, self.gpu.vendor);
        self.layers.extend(larp::cards(&self.releases, self.os, self.gpu.vendor));
        (self.leila, self.vodka) = (leila::LEILA.newest(&self.root), leila::VODKA.newest(&self.root));
        leila::dress(&mut self.layers, &self.root, &self.installs, self.leila.as_ref());
        leila::dress_vodka(&mut self.layers, &self.root, self.vodka.as_ref());
        self.have_at = None;
    }

    /// ADD A GAME YOU ALREADY HAVE: its folder goes into data/installs.txt and its card is shown and chosen.
    pub(super) fn add_install(&mut self, picked: &Path) {
        let status = match installs::add(&self.root, picked, &self.installs) {
            Ok(id) => {
                self.reload_layers();
                let name = self.layers.iter().find(|l| l.id == id).map(|l| l.label).unwrap_or_default();
                self.choice = id;
                self.cfg.set("last", &self.choice);
                format!(
                    "{name} is in your Library. It is used where it stands: its pipelines, saves and settings stay as they are."
                )
            }
            Err(e) => format!("Nothing added. {e}"),
        };
        self.shared.lock().unwrap().status = status;
    }

    /// Takes an install out of PlayVice's list. The install itself stays as it is.
    pub(super) fn forget_install(&mut self, id: &str) {
        let Some(a) = installs::of(&self.installs, id).cloned() else { return };
        let status = match installs::forget(&self.root, &a) {
            Ok(()) => {
                self.reload_layers();
                if !self.layers.iter().any(|l| l.id == self.choice) {
                    self.choice = self.listed().first().map(|l| l.id.to_string()).unwrap_or_default();
                    self.cfg.set("last", &self.choice);
                }
                format!("Taken out of PlayVice's list. The install itself is untouched: {}", a.root.display())
            }
            Err(e) => format!("Not taken out. {e}"),
        };
        self.shared.lock().unwrap().status = status;
    }

    /// What a start is given of this PC: automatic, or as the THIS PC box says.
    pub(super) fn share(&self) -> fit::Share {
        let budget = self.cfg.get("cnf_stream_budget").and_then(|v| v.trim().parse().ok());
        self.fit.share(&self.cpu, self.ram_kib, budget)
    }

    /// The ADD A FORK box: the address goes into data/own-forks.txt and the fork is shown and chosen.
    pub(super) fn add_fork(&mut self) {
        let status = match layers::add_own(&self.root, &self.fork_text, &self.layers, &self.forks) {
            Ok(id) => {
                self.reload_layers();
                self.fork_text.clear();
                let name = self.layers.iter().find(|l| l.id == id).map(|l| l.label).unwrap_or_default();
                self.choice = id;
                format!("{name} is in the list: press Play to build and start it.")
            }
            Err(e) => format!("No fork added. {e}"),
        };
        self.shared.lock().unwrap().status = status;
    }
}
