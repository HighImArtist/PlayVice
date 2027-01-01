//! Pressing Play: what it needs, the save questions and the start itself.
use super::*;

impl App {
    /// The tools the chosen card's Play needs for a build and that are not on this PC.
    pub(super) fn play_needs(&self) -> Vec<&'static tools::Tool> {
        let id = self.choice.as_str();
        let Some(layer) = self.layers.iter().find(|l| l.id == id).filter(|_| self.os == Os::Windows && !installs::is(id)) else {
            return Vec::new();
        };
        let update = leila::follows(&self.newest, id).is_some_and(|(fork, r)| fork.wanted(&self.root, r));
        if layers::ready(id) || self.present(layer) && !update { Vec::new() } else { tools::missing(leila::is(id)) }
    }

    /// The program of the chosen card that NVIDIA's shader heap is set for.
    pub(super) fn heap_exe(&self) -> Option<PathBuf> {
        let l = self.layers.iter().find(|l| l.id == self.choice).filter(|l| layers::larp_like(l.id))?;
        if leila::is(l.id) {
            return leila::bin(&self.root, &self.installs).map(|b| b.join("leila.exe"));
        }
        if let Some(fork) = leila::of(l.id) {
            return Some(self.root.join("layers").join(fork.folder).join("bin").join(fork.exe));
        }
        Some(self.root.join("layers").join(l.file_on(self.os, self.gpu.vendor)))
    }

    /// The new stable release the chosen card's Play asks about first: one that came after what the card runs and
    /// that the player has not answered yet.
    pub(super) fn pending_offer(&self) -> Option<offer::Offer> {
        let id = self.choice.as_str();
        let layer = self.layers.iter().find(|l| l.id == id)?;
        let offer = if let Some(fork) = leila::line(id) {
            // only when its engine is here already: a first build takes the newest release anyway, and a first download
            // the one PlayVice knows
            let newest = leila::follows(&self.newest, id).map(|(_, r)| r);
            let r = newest.filter(|r| self.present(layer) && fork.due(&self.root, r))?;
            offer::Offer {
                key: fork.offer_key(r),
                name: format!("{} {}", fork.name, r.version.text()),
                from: layer.label.to_string(),
                fork: Some(fork.name),
                card: id.to_string(),
            }
        } else if id.starts_with("cnf-") && leila::of(id).is_none() {
            let r = self.releases.iter().filter(|r| r.version.is_final()).max_by_key(|r| r.version)?;
            if larp::of(&self.releases, id).is_some_and(|mine| mine.version >= r.version) {
                return None;
            }
            let end = if id.ends_with("-x") { "-x" } else { "-s" };
            let card = format!("{}{end}", r.version.folder());
            self.layers.iter().find(|l| l.id == card)?;
            offer::Offer {
                key: offer::larp_key(r),
                name: format!("LarpCity {}", r.version.text()),
                from: layer.label.to_string(),
                fork: None,
                card,
            }
        } else {
            return None;
        };
        (offer::choice(&self.root, &offer.key).is_none() && !self.offer_later.contains(&offer.key)).then_some(offer)
    }

    /// Play: a new stable release is asked about first (once), then the chosen card starts.
    pub(super) fn play(&mut self) {
        if let Some(o) = self.pending_offer() {
            (self.offer, self.offer_at) = (Some(o), self.clock);
            return;
        }
        self.play_saves();
    }

    /// The save Play asks about first: one on this PC that is ahead of the chosen build's (follow.rs). Only a build
    /// of PlayVice's own that has a save is asked about: one without a save takes the furthest by itself at its
    /// start, and an install of the player's own is never written to. `Always` asks only about what does not come
    /// by itself: a save that was kept or copied, and one that is larger under a lower number.
    pub(super) fn pending_save(&self) -> Option<SaveOffer> {
        let id = self.choice.as_str();
        if self.follow == follow::Mode::Never || !layers::larp_like(id) || installs::of(&self.installs, id).is_some() {
            return None;
        }
        let own = self.card_data();
        let mine = saves::mark(&saves::title_dir(&own))?;
        let places = self.places();
        let (place, theirs) = follow::newest(&places, &own, Some(&mine), false)?;
        let quiet = follow::unasked(place, &theirs, Some(&mine));
        if self.follow == follow::Mode::Always && quiet {
            return None;
        }
        let folder = self.shared_name();
        // the line of an answer: as it always was for another build's higher number, one of its own kind for the rest
        let key = if quiet {
            format!("save {folder} {}", theirs.count)
        } else {
            format!("larger {folder} {}-{}", theirs.count, theirs.bytes)
        };
        let offer =
            SaveOffer { key, from: place.name.clone(), title: place.title.clone(), to: self.data_label(&folder), theirs, mine };
        (offer::choice(&self.root, &offer.key).is_none()).then_some(offer)
    }

    /// Play, after the question about a release: a save that is further on another build is asked about, then the
    /// chosen card starts.
    pub(super) fn play_saves(&mut self) {
        if let Some(o) = self.pending_save() {
            (self.save_offer, self.save_at) = (Some(o), self.clock);
            return;
        }
        self.play_now();
    }

    pub(super) fn play_now(&mut self) {
        let Some(game_dir) = game_folder(Path::new(self.game_text.trim())) else {
            self.shared.lock().unwrap().status =
                format!("No {} in that folder. Pick the folder of your own copy of the game.", layers::GAME_EXE);
            return;
        };
        if let Some(unit) = run::other_game_running() {
            self.shared.lock().unwrap().status = format!("Another game or test run is going ({unit}). Close it first.");
            return;
        }
        self.game_text = game_dir.display().to_string();
        self.cfg.set("game_dir", &self.game_text);
        self.cfg.set("last", &self.choice);
        // a build that needs tools this PC does not have: asked about first, and installed after a yes
        if let Some(why) = layers::refused(&self.choice, self.gpu.vendor) {
            self.shared.lock().unwrap().status = why;
            return;
        }
        let needs = self.play_needs();
        if !needs.is_empty() {
            (self.tools_offer, self.tools_at) = (Some(needs), self.clock);
            return;
        }
        let ctx = self.ctx(game_dir);
        let id = self.choice.clone();
        let Some(layer) = self.layers.iter().find(|l| l.id == id).cloned() else {
            return;
        };
        let label = layer.label;
        {
            let mut s = self.shared.lock().unwrap();
            s.busy = true;
            s.stop = false;
            s.status = format!("Starting {label}...");
        }
        let (shared, copies) = (self.shared.clone(), self.copies.clone());
        std::thread::spawn(move || {
            let result = worker(&ctx, &layer, &shared);
            // what the game saved is copied at once, not at the next start
            if let Some(place) = copies {
                copy_saves(&ctx.root, &place, &shared);
            }
            let mut s = shared.lock().unwrap();
            s.busy = false;
            s.tail = false;
            s.status = match result {
                Ok(msg) => msg,
                Err(e) => format!("Stopped: {e}"),
            };
        });
    }
}
