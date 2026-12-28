//! The side panels and the status bar.
use super::*;

impl App {
    /// The three lists of the ABOUT panel for a fork of the lists: from its line and, once built, its build record.
    pub(super) fn fork_about(&self, f: &layers::Fork, l: &layers::Layer) -> [Vec<String>; 3] {
        let record = std::fs::read_to_string(self.root.join("layers").join(l.file)).unwrap_or_default();
        let field = |k: &str| {
            record.lines().find_map(|x| x.strip_prefix(k)?.strip_prefix(':')).map(|v| v.trim().to_string()).unwrap_or_default()
        };
        let (what, lab) = match f.note.split_once("Lab: ") {
            Some((a, b)) => (a.trim().trim_end_matches('.').to_string(), Some(b.trim().trim_end_matches('.').to_string())),
            None => (f.note.trim().trim_end_matches('.').to_string(), None),
        };
        let mut build = vec![format!("{}, unchanged: {}", f.name, f.address)];
        if record.is_empty() {
            let version = if f.commit.is_empty() {
                "its newest version".to_string()
            } else {
                format!("the version checked here ({})", &f.commit[..f.commit.len().min(7)])
            };
            let boxed = if self.os == Os::Linux { ", in a closed box without your home folder" } else { "" };
            build.push(format!("Not built yet. Your first Play downloads its source at {version} and builds it on this PC{boxed}: a few minutes, once."));
        } else {
            let commit = field("commit");
            build.push(format!(
                "Built on this PC on {} from its source of {} ({}).",
                field("built"),
                field("commit date"),
                &commit[..commit.len().min(7)]
            ));
            build.push(format!(
                "Started with its own \"{} {}\".",
                field("exe"),
                if field("start") == "play" { "play <game>" } else { "run <game> --execute" }
            ));
        }
        let mut performance = Vec::new();
        if let Some(lab) = lab {
            performance.push(format!("PortWatch Lab, 6 Dec 2026 (its testers' own PCs): {lab}."));
        }
        performance.push("Not measured by PlayVice's maker yet.".to_string());
        let mut needs = Vec::new();
        if !what.is_empty() {
            let mut c = what.chars();
            needs.push(c.next().map(|x| x.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default() + ".");
        }
        needs.push(
            match l.made_for {
                Some(Vendor::Nvidia) => "Made for NVIDIA cards.",
                Some(Vendor::Amd) => "Made for AMD cards.",
                _ => "For NVIDIA and AMD cards, by its own description.",
            }
            .to_string(),
        );
        if !l.windows {
            needs.push("Linux only.".to_string());
        }
        needs.push(if self.os == Os::Linux {
            "Building it needs Rust, clang and bubblewrap (launcher/install.sh checks them) and about 1.5 GB of disk."
        } else {
            "Building it needs Git, Rust and Visual Studio's C++ Build Tools (PlayVice offers to install them) and about 1.5 GB of disk."
        }.to_string());
        [build, performance, needs]
    }

    /// What the chosen fork is, how fast it runs and what it needs.
    pub(super) fn about(&self, ui: &mut egui::Ui, l: &layers::Layer) {
        use egui::{Sense, pos2, vec2};
        let own: [Vec<String>; 3];
        let lists: [Vec<&str>; 3] = if let Some(inf) = info::of(l.id) {
            [inf.build.to_vec(), inf.performance.to_vec(), inf.needs.to_vec()]
        } else if let Some(f) = self.forks.iter().find(|f| f.id == l.id) {
            own = self.fork_about(f, l);
            [0, 1, 2].map(|i| own[i].iter().map(String::as_str).collect())
        } else {
            return;
        };
        theme::glass().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 6.0;
            let sections = [
                ("BUILD", theme::accent(), &lists[0]),
                ("PERFORMANCE", theme::accent(), &lists[1]),
                ("REQUIREMENTS", theme::SUCCESS, &lists[2]),
            ];
            let show = |ui: &mut egui::Ui, (title, colour, lines): (&str, egui::Color32, &Vec<&str>)| {
                ui.label(egui::RichText::new(title).font(theme::display(18.0)).color(colour));
                let (bar, _) = ui.allocate_exact_size(vec2(ui.available_width(), 3.0), Sense::hover());
                ui.painter().hline(bar.x_range(), bar.top(), egui::Stroke::new(1.0, colour.gamma_multiply(0.35)));
                for line in lines {
                    ui.horizontal_top(|ui| {
                        ui.spacing_mut().item_spacing.x = 7.0;
                        let (r, _) = ui.allocate_exact_size(vec2(6.0, 19.0), Sense::hover());
                        ui.painter().circle_filled(pos2(r.center().x, r.top() + 10.0), 2.2, colour);
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(*line).font(theme::body(14.0)).line_height(Some(19.5)).color(theme::INK),
                            )
                            .wrap(),
                        );
                    });
                }
            };
            if ui.available_width() > 720.0 {
                ui.spacing_mut().item_spacing.x = 28.0;
                ui.columns(3, |cols| {
                    for (c, sec) in cols.iter_mut().zip(sections) {
                        c.spacing_mut().item_spacing.y = 6.0;
                        show(c, sec);
                    }
                });
            } else {
                for sec in sections {
                    show(ui, sec);
                    ui.add_space(8.0);
                }
            }
        });
    }

    /// The game's folder and, on Linux, how it is started.
    pub(super) fn game_panel(&mut self, ui: &mut egui::Ui, busy: bool, found: bool) {
        use egui::{Sense, vec2};
        let shown = theme::glass().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 8.0;
            theme::caption(ui, "GAME FOLDER");
            ui.horizontal(|ui| {
                let edit = egui::TextEdit::singleline(&mut self.game_text)
                    .desired_width(ui.available_width() - 136.0)
                    .margin(egui::Margin::symmetric(12, 8))
                    .hint_text("the folder with game_scarlett_master.exe");
                ui.add_enabled(!busy, edit);
                if theme::btn(ui, "BROWSE", vec2(100.0, 34.0), theme::Kind::Plain, !busy).clicked()
                    && let Some(dir) = rfd::FileDialog::new().set_title("The folder with game_scarlett_master.exe").pick_folder()
                {
                    self.game_text = game_folder(&dir).unwrap_or(dir).display().to_string();
                }
            });
            let (dot, text) = if found {
                (theme::SUCCESS, format!("{} found", layers::GAME_EXE))
            } else {
                (theme::WARN, format!("Pick the folder of your own copy of the game (with {}).", layers::GAME_EXE))
            };
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                let (r, _) = ui.allocate_exact_size(vec2(10.0, 20.0), Sense::hover());
                ui.painter().circle_filled(r.center(), 4.0, dot);
                ui.add(egui::Label::new(egui::RichText::new(text).color(theme::MUTED)).wrap());
            });
            if self.os == Os::Linux {
                ui.add_space(2.0);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing.x = 22.0;
                    if ui
                        .add_enabled(
                            self.have_bwrap && !busy,
                            egui::Checkbox::new(&mut self.sandbox, "Closed sandbox (no network, home folder hidden)"),
                        )
                        .changed()
                    {
                        self.cfg.set("sandbox", if self.sandbox { "1" } else { "0" });
                    }
                    if ui
                        .add_enabled(self.have_gamescope && !busy, egui::Checkbox::new(&mut self.gamescope, "gamescope window"))
                        .changed()
                    {
                        self.cfg.set("gamescope", if self.gamescope { "1" } else { "0" });
                    }
                });
                if !self.have_bwrap {
                    ui.label(
                        egui::RichText::new("bubblewrap is not installed: games run without the sandbox.").color(theme::MUTED),
                    );
                }
            }
        });
        winter::snow_cap(ui.painter(), shown.response.rect, 14.0, 5);
    }

    /// What was found of this PC, in one line.
    pub(super) fn pc_line(&self) -> String {
        let mut text = format!(
            "{}: {} cores, {} threads.",
            if self.cpu.name.is_empty() { "Processor" } else { &self.cpu.name },
            self.cpu.cores.len(),
            self.cpu.threads()
        );
        if let Some(kib) = self.ram_kib {
            // what the system can use is a little under what is fitted: the even number above it
            let gb = (kib as f64 / (1024.0 * 1024.0)).ceil() as u64;
            text.push_str(&format!(" Memory: {} GB.", gb + gb % 2));
        }
        match self.gpu.mem_mib {
            Some(mib) => text.push_str(&format!(" Card: {}, {:.0} GB.", self.gpu.name, mib as f64 / 1024.0)),
            None => text.push_str(&format!(" Card: {}.", self.gpu.name)),
        }
        text
    }

    /// What a start takes of this PC now, in sentences.
    pub(super) fn share_lines(&self) -> Vec<String> {
        let share = self.share();
        let threads = self.cpu.threads().max(1);
        let mut v = Vec::new();
        v.push(match &share.cpus {
            None => format!("A game gets all {threads} processor threads."),
            Some(c) if self.os == Os::Linux => {
                format!("A game sees and uses {} of the {threads} processor threads (processors {}).", c.len(), fit::ranges(c))
            }
            Some(c) => {
                format!("A game is held to {} of the {threads} processor threads (processors {}).", c.len(), fit::ranges(c))
            }
        });
        v.push(if self.fit.auto {
            format!(
                "A build takes {} of them, at the lowest priority: two stay free, and no more than one for every 3 GB of memory.",
                share.build_jobs
            )
        } else {
            format!("A build takes {} of them, at the lowest priority.", share.build_jobs)
        });
        if let Some(mb) = share.stream_budget {
            v.push(format!("LarpCity: a stream budget of {mb} MB (cnf_stream_budget in data/play.cfg)."));
        }
        v
    }

    /// THIS PC: what was found, and how much of it a start takes: fitted by PlayVice, or set here by hand.
    pub(super) fn pc_panel(&mut self, ui: &mut egui::Ui, busy: bool) {
        let (cores, threads) = (self.cpu.cores.len().max(1), self.cpu.threads().max(1));
        let shown = theme::glass().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 8.0;
            theme::caption(ui, "THIS PC");
            ui.add(egui::Label::new(egui::RichText::new(self.pc_line()).color(theme::MUTED)).wrap());
            let mut changed = false;
            ui.add_enabled_ui(!busy, |ui| {
                let mut chosen = if self.fit.auto { 0 } else { 1 };
                ui.push_id("fit", |ui| {
                    theme::segmented(ui, 300.0, &["AUTOMATIC".to_string(), "BY HAND".to_string()], &mut chosen)
                });
                changed |= (chosen == 0) != self.fit.auto;
                self.fit.auto = chosen == 0;
                if !self.fit.auto {
                    ui.spacing_mut().slider_width = 220.0;
                    egui::Grid::new("fit").num_columns(3).spacing([16.0, 8.0]).show(ui, |ui| {
                        ui.label("Cores for a game");
                        changed |= ui.add(egui::Slider::new(&mut self.fit.cores, 1..=cores)).changed();
                        if self.cpu.paired() {
                            changed |= ui.checkbox(&mut self.fit.every_thread, "every thread of each core").changed();
                        }
                        ui.end_row();
                        ui.label("Threads for a build");
                        changed |= ui.add(egui::Slider::new(&mut self.fit.build_threads, 1..=threads)).changed();
                        ui.end_row();
                    });
                }
            });
            for line in self.share_lines() {
                ui.add(egui::Label::new(egui::RichText::new(line).color(theme::MUTED)).wrap());
            }
            // written when the mouse lets go of a slider, not with every step of it
            self.fit_unsaved |= changed;
            if self.fit_unsaved && !ui.input(|i| i.pointer.any_down()) {
                for (k, v) in self.fit.save() {
                    self.cfg.set(k, &v);
                }
                self.fit_unsaved = false;
            }
        });
        winter::snow_cap(ui.painter(), shown.response.rect, 14.0, 7);
    }

    /// The bar at the bottom: what is going on, and the folders with the logs and the saves.
    pub(super) fn status_bar(&mut self, ui: &mut egui::Ui, busy: bool, status: &str, log: Option<&Path>, tail: bool) {
        use egui::{Align, Layout, Sense, vec2};
        let colour = if busy {
            theme::accent()
        } else if status.starts_with("Stopped")
            || status.starts_with("No ")
            || status.starts_with("Not ")
            || status.contains("ended with code")
            || status.starts_with("Another")
        {
            theme::WARN
        } else {
            theme::SUCCESS
        };
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            let (r, _) = ui.allocate_exact_size(vec2(12.0, 30.0), Sense::hover());
            ui.painter().circle_filled(r.center(), 5.0, colour);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if theme::btn(ui, "SAVES", vec2(84.0, 30.0), theme::Kind::Plain, true).clicked() {
                    open_folder(&self.root.join("data"));
                }
                if theme::btn(ui, "LOGS", vec2(84.0, 30.0), theme::Kind::Plain, true).clicked() {
                    open_folder(&self.root.join("data").join("logs"));
                }
                if theme::btn(ui, "COPY LOG", vec2(104.0, 30.0), theme::Kind::Plain, true).on_hover_text("Copies one text for somebody who helps you: PlayVice's version, your PC, the chosen card and the newest log, without your name. Paste it in a chat or an issue.").clicked() {
                    ui.ctx().copy_text(self.help_text(status));
                    let mut s = self.shared.lock().unwrap();
                    if !s.busy {
                        s.status = "Copied, without your name in it. Paste it where you ask for help.".to_string();
                    }
                }
                // the start that is going on, as the layer itself counts it
                if let Some(w) = self.live.filter(|_| busy) {
                    let mut text = format!("{:.0} FPS   {:.1} ms", w.fps, w.ms);
                    if let Some(slow) = w.slow_fps() {
                        text.push_str(&format!("   1% LOW {slow:.0}"));
                    }
                    ui.label(egui::RichText::new(text).font(theme::strong(14.5)).color(theme::accent())).on_hover_text("The layer's own count over the last five seconds, from its log. 1% LOW is the rate of the slowest frame in a hundred.");
                    ui.add_space(6.0);
                }
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    ui.add(egui::Label::new(egui::RichText::new(status).font(theme::strong(15.0)).color(theme::INK)).wrap());
                });
            });
        });
        if let Some(l) = log {
            let progress = if tail { last_line(l) } else { None };
            let text = match progress {
                Some(line) => format!("{line}\nLog: {}", l.display()),
                None => format!("Log: {}", l.display()),
            };
            ui.label(egui::RichText::new(text).small().color(theme::MUTED));
        }
    }
}
