//! The window's three pages and the bar at the top that switches them: Play (the deck with the chosen build in it, its
//! quick settings, the shelf with the other builds and what stands in the way), Library (every build, with Play and
//! Uninstall) and Settings (larp's own settings file as a page, PlayVice's switches, this PC with its real frame
//! rate, the saves), and the check of this PC that opens over them.

use std::path::PathBuf;

use eframe::egui::{self, Align, Color32, CornerRadius, Layout, Rect, Sense, Shape, Stroke, UiBuilder, Vec2, pos2, vec2};

use crate::system::{Os, Vendor};
use crate::theme::{Kind, Sign};
use crate::{App, cnf, deck, fx, larpini, layers, makers, mods, offer, saves, theme};

/// The settings page's sections.
const TABS: [&str; 8] = ["Graphics", "Quality", "Game", "Mods", "Controls", "This PC", "Saves", "About"];
const TAB_GAME: usize = 2;
pub(crate) const TAB_MODS: usize = 3;
const TAB_PC: usize = 5;
const TAB_SAVES: usize = 6;

/// The Graphics section's groups: larp's keys of `[picture]` in the order a player looks for them.
const GROUPS: [(&str, &[&str]); 3] = [
    (
        "RESOLUTION AND UPSCALING",
        &["resolution", "display_mode", "upscaler", "upscaler_mode", "upscaler_sharpening", "scaling_mode", "taa"],
    ),
    (
        "FRAMES",
        &[
            "frame_rate",
            "frame_generation",
            "frame_generator",
            "reflex",
            "antilag2",
            "anti_lag",
            "frame_pacing",
            "sync_interval",
            "background_fps",
        ],
    ),
    (
        "PICTURE",
        &[
            "texture_detail",
            "motion_blur",
            "motion_blur_limit",
            "motion_blur_scale",
            "gamma",
            "film_grain",
            "vignette",
            "lens_flares",
        ],
    ),
];
/// The keys of `[picture]` the Game section shows.
const GAME_KEYS: [&str; 7] = [
    "first_person",
    "first_person_on_foot",
    "first_person_vehicle",
    "first_person_fov",
    "weather_fix",
    "rain_fix",
    "weather_rain_sky",
];
/// The ones the Controls section shows, before what the file has under `[controller]`.
const CONTROL_KEYS: [&str; 7] = [
    "left_stick_sensitivity",
    "left_stick_curve",
    "right_stick_sensitivity",
    "right_stick_curve",
    "menu_key",
    "first_person_key",
    "panel_key",
];
/// The Play page's quick settings: larp's key and the line's name.
const QUICK: [(&str, &str); 7] = [
    ("upscaler", "Upscaler"),
    ("upscaler_mode", "Mode"),
    ("frame_generation", "Frame gen"),
    ("frame_rate", "Frame cap"),
    ("reflex", "Reflex"),
    ("first_person", "First person"),
    // (LarpCity has one for each since 1.4)
    ("first_person_on_foot", "First person"),
];
/// The layer's own frame counter in the game: what data/play.cfg keeps, and the pick's text.
const COUNTER: [(&str, &str); 3] = [("", "OFF"), ("mini", "SMALL"), ("medium", "FULL")];
const COUNTER_ABOUT: &str = "The layer's own panel in a corner of the game: the frame rate and the frame time as it counts them itself. FULL adds its other counters. F9 switches it while you play.";

const NO_FILE: &str =
    "This build writes its settings file when it starts the game for the first time. Press Play once, then set it here.";
const NOT_LARP: &str =
    "PlayVice reads the settings of LarpCity builds. This build keeps its own: its menu in the game sets them.";
const PERF_ABOUT: &str = "Counted by the layer itself and read from its log: a line every five seconds, menus and loading screens left out. Frames that frame generation adds may not be in it.";

fn page_frame() -> egui::Frame {
    egui::Frame::NONE.inner_margin(egui::Margin { left: 28, right: 28, top: 22, bottom: 22 })
}

/// A value as a pick shows it.
fn shown(value: &str) -> String {
    value.to_uppercase()
}

/// A value as the quick settings show it: short enough for a row of them, shorter still where room is tight.
fn quick_text(value: &str, tight: bool) -> String {
    match (value, tight) {
        ("ultra performance", false) => "ULTRA PERF".to_string(),
        ("ultra performance", true) => "U.PERF".to_string(),
        ("ultra quality", true) => "U.QUAL".to_string(),
        ("quality", true) => "QUAL".to_string(),
        ("balanced", true) => "BAL".to_string(),
        ("performance", true) => "PERF".to_string(),
        (v, _) => v.to_uppercase(),
    }
}

/// A button at a place of its own (inside something already laid out).
fn button_at(ui: &mut egui::Ui, r: Rect, text: &str, enabled: bool, kind: Kind) -> bool {
    let mut child = ui.new_child(
        UiBuilder::new()
            .id_salt((text, r.left() as i32, r.top() as i32))
            .max_rect(r)
            .layout(Layout::left_to_right(Align::Center)),
    );
    theme::btn(&mut child, text, r.size(), kind, enabled).clicked()
}

/// A card with a caption over its rows; its edge lights up where the pointer is near.
fn group(ui: &mut egui::Ui, title: &str, body: impl FnOnce(&mut egui::Ui)) {
    let shown = theme::glass().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.spacing_mut().item_spacing.y = 6.0;
        theme::caption(ui, title);
        ui.add_space(2.0);
        body(ui);
    });
    fx::lit_edge(ui.painter(), shown.response.rect, 14.0, fx::get(ui.ctx()), 0.0, false);
    ui.add_space(16.0);
}

/// A quiet paragraph.
fn note(ui: &mut egui::Ui, text: &str) {
    ui.add(egui::Label::new(egui::RichText::new(text).font(theme::body(13.5)).color(theme::MUTED)).wrap());
    ui.add_space(10.0);
}

/// A switch of PlayVice's own as a settings row; gives the new state when it was clicked.
fn switch(ui: &mut egui::Ui, title: &str, about: &str, on: bool, enabled: bool) -> Option<bool> {
    theme::setting_row(ui, title, about, |ui| theme::toggle(ui, on, enabled)).then_some(!on)
}

/// One option of larp's settings file as a row: picks for a short list, a drop-down for a long one, a slider for a
/// range. Gives the value that was picked.
fn opt_row(ui: &mut egui::Ui, o: &larpini::Opt, enabled: bool) -> Option<String> {
    let about = match (o.about.is_empty(), o.when.is_empty()) {
        (false, false) => format!("{} {}.", o.about, o.when),
        (false, true) => o.about.clone(),
        (true, false) => format!("{}.", o.when),
        (true, true) => String::new(),
    };
    theme::setting_row(ui, &o.title, &about, |ui| {
        let mut picked = None;
        if let Some((lo, hi)) = o.range {
            let unset = o.value.is_empty() || o.value == "default";
            if theme::btn(ui, "DEFAULT", vec2(78.0, 28.0), Kind::Plain, enabled && !unset).clicked() {
                picked = Some("default".to_string());
            }
            // the slider's own number while it is dragged; written when the mouse lets go
            let id = ui.scope_id().with(("range", &o.key));
            let held = ui.data(|d| d.get_temp::<Option<i64>>(id)).flatten();
            let mut n = held.unwrap_or_else(|| o.value.parse().unwrap_or(lo + (hi - lo) / 2));
            ui.spacing_mut().slider_width = 170.0;
            let resp = ui.add_enabled(enabled, egui::Slider::new(&mut n, lo..=hi));
            if resp.dragged() {
                ui.data_mut(|d| d.insert_temp(id, Some(n)));
            } else if held.is_some() || resp.changed() {
                ui.data_mut(|d| d.insert_temp(id, None::<i64>));
                picked = Some(n.to_string());
            }
        } else if o.values.len() <= 5 && o.values.iter().map(String::len).sum::<usize>() <= 36 {
            let texts: Vec<String> = o.values.iter().map(|v| shown(v)).collect();
            let refs: Vec<&str> = texts.iter().map(String::as_str).collect();
            let chosen = o.values.iter().position(|v| v.eq_ignore_ascii_case(&o.value));
            if let Some(i) = theme::picks(ui, &o.key, &refs, chosen, enabled) {
                picked = Some(o.values[i].clone());
            }
        } else {
            ui.add_enabled_ui(enabled, |ui| {
                egui::ComboBox::from_id_salt(("opt", &o.key)).selected_text(shown(&o.value)).width(190.0).show_ui(ui, |ui| {
                    for v in &o.values {
                        let on = v.eq_ignore_ascii_case(&o.value);
                        if ui.selectable_label(on, shown(v)).clicked() && !on {
                            picked = Some(v.clone());
                        }
                    }
                });
            });
        }
        picked
    })
}

/// Line `n` of the quick settings, in a place of its own in `body`: its name at the left, its picks at the right.
fn quick_line<R>(ui: &mut egui::Ui, body: Rect, n: usize, name: &str, control: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let r = Rect::from_min_size(pos2(body.left(), body.top() + 35.0 * n as f32), vec2(body.width(), 30.0));
    let mut child = ui.new_child(UiBuilder::new().id_salt(("quick", n)).max_rect(r).layout(Layout::left_to_right(Align::Center)));
    child.set_clip_rect(r.intersect(ui.clip_rect()));
    child.label(egui::RichText::new(name).font(theme::strong(13.0)).color(theme::MUTED));
    child.with_layout(Layout::right_to_left(Align::Center), control).inner
}

/// How long ago something was, in a few words.
fn ago(when: std::time::SystemTime) -> String {
    let secs = when.elapsed().map(|d| d.as_secs()).unwrap_or(0);
    match secs {
        0..=119 => "just now".to_string(),
        120..=7199 => format!("{} minutes ago", secs / 60),
        7200..=172_799 => format!("{} hours ago", secs / 3600),
        _ => format!("{} days ago", secs / 86_400),
    }
}

/// The top of a frame-rate scale that holds `most`.
fn scale_top(most: f32) -> f32 {
    [30.0, 60.0, 90.0, 120.0, 180.0, 240.0, 360.0].into_iter().find(|t| most <= *t + 0.5).unwrap_or(480.0)
}

impl App {
    /// A page's scroll area (PLAY_SHOT_SCROLL=<pixels>: a design picture taken that far down).
    fn scroll(&self, salt: impl std::hash::Hash + std::fmt::Debug) -> egui::ScrollArea {
        let area = egui::ScrollArea::vertical().id_salt(salt).auto_shrink([false, false]);
        match self.shot.as_ref().and_then(|_| std::env::var("PLAY_SHOT_SCROLL").ok()).and_then(|v| v.parse::<f32>().ok()) {
            Some(y) => area.vertical_scroll_offset(y),
            None => area,
        }
    }

    fn say(&self, text: String) {
        self.shared.lock().unwrap().status = text;
    }

    fn choose(&mut self, id: &str) {
        if self.choice != id {
            self.choice = id.to_string();
            self.cfg.set("last", id);
            self.confirm = None;
        }
    }

    /// The chosen card's two consoles, when it has both: Series S's id, Series X's, and which is chosen.
    fn consoles(&self) -> Option<(String, String, usize)> {
        let (stem, which) = match (self.choice.strip_suffix("-s"), self.choice.strip_suffix("-x")) {
            (Some(s), _) => (s, 0),
            (_, Some(s)) => (s, 1),
            _ => return None,
        };
        let (s, x) = (format!("{stem}-s"), format!("{stem}-x"));
        (self.layers.iter().any(|l| l.id == s) && self.layers.iter().any(|l| l.id == x)).then_some((s, x, which))
    }

    fn pick_game_folder(&mut self) {
        if let Some(dir) = rfd::FileDialog::new().set_title("The folder with game_scarlett_master.exe").pick_folder() {
            self.game_text = crate::game_folder(&dir).unwrap_or(dir).display().to_string();
            if crate::game_folder(std::path::Path::new(&self.game_text)).is_some() {
                self.cfg.set("game_dir", &self.game_text);
            }
        }
    }

    /// The layer's frame counter in the game is set to place `i` of COUNTER.
    fn set_counter(&mut self, i: usize) {
        self.panel = COUNTER[i].0.to_string();
        self.cfg.set("fps_counter", if self.panel.is_empty() { "off" } else { &self.panel });
    }

    fn counter_at(&self) -> usize {
        COUNTER.iter().position(|(k, _)| *k == self.panel).unwrap_or(0)
    }

    /// The bar at the top: PlayVice's picture and name, the three pages, and what was found of this PC.
    pub(crate) fn head(&mut self, ui: &mut egui::Ui) {
        let r = ui.max_rect();
        let p = ui.painter().clone();
        let pic = Rect::from_center_size(pos2(r.left() + 19.0, r.center().y), Vec2::splat(38.0));
        if let Some(t) = &self.brand {
            p.image(t.id(), pic, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
        }
        let g = p.layout_no_wrap("PLAYVICE".to_string(), theme::brand(18.0), Color32::WHITE);
        let wide = g.size().x;
        p.galley(pos2(pic.right() + 12.0, r.center().y - 17.0), g, Color32::WHITE);
        p.text(
            pos2(pic.right() + 13.0, r.center().y + 13.0),
            egui::Align2::LEFT_CENTER,
            crate::update::VERSION,
            theme::body(11.5),
            theme::MUTED,
        );
        let left = pic.right() + 12.0 + wide + 34.0;
        let tabs = Rect::from_min_max(pos2(left, r.top()), pos2(left + 390.0, r.bottom()));
        if let Some(nav) = theme::tabs(ui, tabs, self.page) {
            self.go(nav, None);
        }
        theme::pills(&p, pos2(r.right(), r.center().y - 13.0), tabs.right() + 16.0, &self.system_pills());
    }

    // ------------------------------------------------------------------------------------------------ Play

    pub(crate) fn play_page(&mut self, ui: &mut egui::Ui, busy: bool, found: bool, can_play: bool) {
        let layer = self.layers.iter().find(|l| l.id == self.choice).cloned();
        let since = self.shown_at;
        self.scroll("play").show(ui, |ui| {
            page_frame().show(ui, |ui| {
                let w = ui.available_width();
                let missing = if self.os == Os::Linux && self.proton.is_none() {
                    Some("Install Proton Experimental in Steam (Library, then Tools) first.")
                } else if self.os == Os::Windows
                    && !self.vc_runtime
                    && layer.as_ref().is_some_and(|l| layers::ready(l.id) && !self.has(l))
                {
                    Some("Microsoft's Visual C++ runtime is not on this PC. Play installs it first. Windows asks for permission, sometimes only with a flashing shield in the taskbar: click it, then Yes.")
                } else if self.os == Os::Windows && !self.vc_runtime {
                    Some("Install Microsoft's Visual C++ Redistributable (x64) first: https://aka.ms/vc14/vc_redist.x64.exe")
                } else {
                    None
                };
                if let Some(text) = missing {
                    egui::Frame::NONE
                        .fill(theme::WARN.gamma_multiply(0.12))
                        .stroke(Stroke::new(1.0, theme::WARN.gamma_multiply(0.6)))
                        .corner_radius(CornerRadius::same(10))
                        .inner_margin(egui::Margin::symmetric(14, 10))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.add(
                                egui::Label::new(egui::RichText::new(text).font(theme::strong(14.0)).color(theme::WARN)).wrap(),
                            );
                        });
                    ui.add_space(10.0);
                }
                // wide enough: the quick settings stand beside the deck; else under the shelf
                const QUICK_WIDE: f32 = 352.0;
                let beside = w >= 1060.0;
                fx::arriving(ui, since, 0, |ui| {
                    let (rect, _) = ui.allocate_exact_size(vec2(w, 396.0), Sense::hover());
                    let front = if beside { rect.with_max_x(rect.right() - QUICK_WIDE - 18.0) } else { rect };
                    self.deck(ui, front, layer.as_ref(), busy, found, can_play);
                    if beside {
                        self.quick(ui, rect.with_min_x(front.right() + 18.0), busy);
                    }
                });
                ui.add_space(18.0);
                fx::arriving(ui, since, 1, |ui| self.shelf(ui, busy));
                ui.add_space(16.0);
                if !beside {
                    let (rect, _) = ui.allocate_exact_size(vec2(w, 340.0), Sense::hover());
                    self.quick(ui, rect, busy);
                    ui.add_space(16.0);
                }
                fx::arriving(ui, since, 2, |ui| self.tiles(ui, layer.as_ref(), found));
                if let Some(l) = &layer {
                    ui.add_space(14.0);
                    fx::arriving(ui, since, 3, |ui| self.about(ui, l));
                }
            });
        });
    }

    /// The deck: the chosen build as the cassette in it, a display with what it waits for, the needle of the frame rate
    /// and the keys. A click on the cassette plays too.
    fn deck(&mut self, ui: &mut egui::Ui, rect: Rect, layer: Option<&layers::Layer>, busy: bool, found: bool, can_play: bool) {
        let f = fx::get(ui.ctx());
        let p = ui.painter().clone();
        let id = ui.scope_id().with("deck");

        let present = layer.is_some_and(|l| self.has(l));
        let buildable = layer.is_some_and(|l| self.can_build(l));
        let gone = !present && layer.is_some_and(|l| crate::installs::is(l.id));
        let ready = layer.is_some_and(|l| layers::ready(l.id));
        let refused = layer.and_then(|l| layers::refused(l.id, self.gpu.vendor));
        let building = busy && {
            let s = self.shared.lock().unwrap();
            s.tail || s.status.starts_with("Building") || s.status.starts_with("Downloading")
        };
        let other = layer.and_then(|l| l.made_for).filter(|m| *m != self.gpu.vendor && self.gpu.vendor != Vendor::Other);
        let (state, hint, tone): (&str, &str, Color32) = if busy {
            (
                match (building, ready) {
                    (true, true) => "Downloading",
                    (true, false) => "Building",
                    _ => "Playing",
                },
                "The line at the bottom says what is going on. STOP ends it.",
                theme::gold(),
            )
        } else if layer.is_none() {
            ("No tape in the deck", "Pick a build from the shelf below.", theme::MUTED)
        } else if let Some(why) = &refused {
            ("Not for this card", why.as_str(), theme::WARN)
        } else if gone {
            ("Install not found", "Its folder was moved or removed. Add it again in the Library.", theme::WARN)
        } else if !present && !buildable {
            (
                "Not in this package",
                "This copy of PlayVice came without this build, and without the scripts that make it.",
                theme::WARN,
            )
        } else if !found {
            (
                "Pick your game folder",
                "The folder of your own copy of the game: the one with game_scarlett_master.exe in it.",
                theme::WARN,
            )
        } else if !present && ready {
            (
                "Downloads on first Play",
                "Its makers' own release, checked before it is used. Nothing is compiled: it is a download of a few hundred MB, once.",
                theme::accent(),
            )
        } else if !present {
            (
                "Builds on first Play",
                "It is made ready on this PC before the game starts, once. That takes a while; the line at the bottom shows it.",
                theme::accent(),
            )
        } else if other.is_some() {
            (
                "Made for another card",
                "This build is made for another maker's graphics card than the one in this PC.",
                theme::WARN,
            )
        } else if layer.is_some_and(|l| layers::apart(l.id)) {
            ("Ready to play", "It opens its own window, and its own settings are in there.", theme::SUCCESS)
        } else if layer.is_some_and(|l| l.id.starts_with("own-leila-")) {
            ("Ready to play", "It runs where it stands, with the choices its own launcher saved.", theme::SUCCESS)
        } else {
            ("Ready to play", "The quick settings are this build's own, the same ones as its F10 menu.", theme::SUCCESS)
        };
        let can_play = can_play && refused.is_none();
        let mode = if busy {
            theme::CardMode::Busy
        } else if can_play {
            theme::CardMode::Play
        } else {
            theme::CardMode::Blocked
        };
        let playing = busy && !building;

        deck::plate(&p, rect, 16.0);
        let inner = rect.shrink2(vec2(28.0, 26.0));
        let low = 104.0;
        let high = inner.height() - low - 18.0;
        let bay = Rect::from_min_size(inner.min, vec2((high - 20.0) * 1.58 + 28.0, high));
        let screen = Rect::from_min_max(pos2(bay.right() + 16.0, bay.top()), pos2(inner.right(), bay.bottom()));

        // the bay with the cassette; a lamp behind it when it turns
        deck::bay(&p, bay, 10.0);
        if busy {
            fx::light(&p.with_clip_rect(bay.shrink(2.0)), bay.center(), bay.width() * 0.62, theme::with_alpha(theme::gold(), 70));
        }
        let cassette_resp =
            ui.interact(bay, id.with("cassette"), if mode == theme::CardMode::Play { Sense::click() } else { Sense::hover() });
        let near =
            ui.ctx().animate_bool_with_time(id.with("near"), mode == theme::CardMode::Play && cassette_resp.hovered(), 0.16);
        let place = bay.shrink(11.0 - 3.0 * near);
        if let Some(l) = layer {
            let (name, version) = deck::names(l.label);
            let (turn, wound) = match (busy, building) {
                (true, true) => ((f.t * 7.0) as f32, ((f.t / 14.0).fract()) as f32),
                (true, false) => ((f.t * 1.7) as f32, 0.30 + 0.25 * (f.t / 90.0).sin() as f32),
                _ => (0.35, 0.04),
            };
            let tape = deck::Tape {
                name,
                version,
                side: match self.consoles() {
                    Some((_, _, 0)) => "S",
                    Some(_) => "X",
                    None => "",
                },
                stripe: deck::stripe(l.id),
                turn,
                wound,
                here: present,
            };
            deck::cassette(&p, place, &tape, f);
        } else {
            p.text(bay.center(), egui::Align2::CENTER_CENTER, "NO TAPE", theme::display(22.0), theme::FAINT);
        }
        if near > 0.0 {
            let c = bay.center() + vec2(0.0, 2.0);
            p.circle_filled(c, 30.0 * near, theme::with_alpha(theme::berry(), 240));
            theme::sign(
                &p,
                Sign::Play,
                c + vec2(2.0, 0.0),
                21.0 * near,
                theme::with_alpha(theme::ON_ACCENT, (255.0 * near) as u8),
            );
        }
        let mut play = mode == theme::CardMode::Play && cassette_resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked();

        // the display
        deck::bay(&p, screen, 10.0);
        let text = p.with_clip_rect(screen.shrink(2.0).intersect(ui.clip_rect()));
        fx::light(&text, pos2(screen.left() + 60.0, screen.top()), screen.width() * 0.7, theme::with_alpha(tone, 26));
        let left = screen.left() + 18.0;
        let room = screen.width() - 36.0;
        let tag = match mode {
            theme::CardMode::Play => ("READY", theme::SUCCESS),
            theme::CardMode::Busy => (if building { "MAKING IT READY" } else { "RUNNING" }, theme::gold()),
            theme::CardMode::Blocked => (if !found && refused.is_none() { "NO GAME FOLDER" } else { "NOT READY" }, theme::WARN),
        };
        theme::tag(&text, pos2(left - 2.0, screen.top() + 16.0), tag.0, tag.1, f);
        let mut size = 40.0;
        let long = text.layout_no_wrap(state.to_uppercase(), theme::display(size), tone).size().x;
        if long > room {
            size *= room / long;
        }
        text.text(pos2(left, screen.top() + 86.0), egui::Align2::LEFT_BOTTOM, state.to_uppercase(), theme::display(size), tone);
        if let Some(l) = layer {
            text.galley(
                pos2(left, screen.top() + 88.0),
                theme::elided(&text, l.label, theme::strong(15.0), Color32::WHITE, room),
                Color32::WHITE,
            );
        }
        let live = self.live.filter(|_| playing);
        let said = match live {
            Some(live) => {
                let mut line = format!("{:.0} FPS, {:.1} ms a frame", live.fps, live.ms);
                if let Some(slow) = live.slow_fps() {
                    line.push_str(&format!(", 1% low {slow:.0}"));
                }
                if let Some(card) = live.card {
                    line.push_str(&format!(", card {card}% busy"));
                }
                line
            }
            None => hint.to_string(),
        };
        text.galley(
            pos2(left, screen.top() + 114.0),
            theme::wrapped(&text, &said, theme::body(14.0), theme::MUTED, room, 4),
            theme::MUTED,
        );
        if let Some(l) = layer {
            let chips = p.with_clip_rect(screen.shrink2(vec2(16.0, 0.0)).intersect(ui.clip_rect()));
            theme::chips(&chips, pos2(left, screen.bottom() - 40.0), &self.chips(l, present));
        }

        // the needle: now, or the last session's usual rate
        let wide = (inner.width() * 0.34).clamp(220.0, 300.0);
        let dial = Rect::from_min_max(pos2(inner.right() - wide, inner.bottom() - low), inner.max);
        let last = self.last_session();
        let value = live.map(|l| l.fps).or(if busy { None } else { last.as_ref().map(|s| s.median) });
        let most = live.map(|l| l.fps).into_iter().chain(last.as_ref().map(|s| s.high)).fold(60.0, f32::max);
        deck::needle(&p, dial, value, scale_top(most).max(90.0), live.is_some(), f);
        let caption = match (live, &last) {
            (Some(_), _) => "NOW",
            (None, Some(_)) if !busy => "LAST SESSION",
            _ => "",
        };
        p.text(
            dial.left_top() + vec2(14.0, 12.0),
            egui::Align2::LEFT_TOP,
            caption,
            theme::display(11.0),
            theme::rgba(0x2a, 0x24, 0x20, 200),
        );

        // the keys
        let keys = Rect::from_min_max(pos2(inner.left(), dial.top()), pos2(dial.left() - 24.0, inner.bottom()));
        let gap = 10.0;
        let print = theme::set().print;
        let unit = (keys.width() - 2.0 * gap) / 4.0;
        let top = keys.top() + 24.0;
        let at = |from: f32, n: f32| {
            Rect::from_min_max(pos2(keys.left() + from, top), pos2(keys.left() + from + n, keys.bottom() - 2.0))
        };
        let (k1, k2, k3) = (at(0.0, unit * 2.0), at(unit * 2.0 + gap, unit), at(unit * 3.0 + gap * 2.0, unit));
        for (k, t) in [(k1, if playing { "NOW PLAYING" } else { "START THE GAME" }), (k2, "STOP"), (k3, "GAME FOLDER")] {
            p.text(pos2(k.center().x, keys.top() + 9.0), egui::Align2::CENTER_CENTER, t, theme::display(13.0), print);
        }
        if theme::key(ui, k1, "play", "PLAY", Some(Sign::Play), theme::berry(), busy, can_play).clicked() && can_play {
            play = true;
        }
        let plain = theme::mix(theme::set().plate_a, Color32::WHITE, 0.10);
        if theme::key(ui, k2, "stop", "", Some(Sign::Stop), plain, false, busy).clicked() {
            self.shared.lock().unwrap().stop = true;
        }
        let folder = if !found && layer.is_some() { theme::gold() } else { plain };
        if theme::key(ui, k3, "folder", "", Some(Sign::Folder), folder, false, !busy).clicked() {
            self.pick_game_folder();
        }
        if play {
            self.play();
        }
    }

    /// The builds as tapes: one for each, its two consoles together. Gives each one's ids, the one it shows first.
    fn tapes(&self) -> Vec<Vec<layers::Layer>> {
        let stem = |id: &str| id.strip_suffix("-s").or(id.strip_suffix("-x")).unwrap_or(id).to_string();
        let mut out: Vec<(String, Vec<layers::Layer>)> = Vec::new();
        for l in self.listed() {
            let s = stem(l.id);
            match out.iter_mut().find(|(o, _)| *o == s) {
                Some((_, v)) => v.push(l),
                None => out.push((s, vec![l])),
            }
        }
        out.into_iter().map(|(_, v)| v).collect()
    }

    /// Which of a tape's sides is up: the chosen one, else one that is on this PC, else the first.
    fn side_up(&self, tape: &[layers::Layer]) -> usize {
        tape.iter().position(|l| l.id == self.choice).or_else(|| tape.iter().position(|l| self.has(l))).unwrap_or(0)
    }

    /// The shelf under the deck: the builds as small cassettes; a click puts one in the deck.
    fn shelf(&mut self, ui: &mut egui::Ui, busy: bool) {
        let f = fx::get(ui.ctx());
        let w = ui.available_width();
        let tapes = self.tapes();
        let labels: Vec<&str> = tapes.iter().flatten().map(|l| l.label).collect();
        let (gap, least) = (14.0, 138.0);
        let fit = (((w + gap) / (least + gap)) as usize).max(1);
        // the chosen one is always among the ones that are shown
        let mut order: Vec<usize> = (0..tapes.len()).collect();
        if let Some(at) = tapes.iter().position(|t| t.iter().any(|l| l.id == self.choice)).filter(|at| *at >= fit) {
            order.remove(at);
            order.insert(fit - 1, at);
        }
        let shown = order.len().min(fit);
        let each = ((w + gap) / shown.max(1) as f32 - gap).min(186.0);
        let high = each / 1.58;
        let (rect, _) = ui.allocate_exact_size(vec2(w, 26.0 + high + 16.0), Sense::hover());
        let p = ui.painter().clone();
        p.galley(rect.min, theme::spaced(&p, "YOUR TAPES", 14.0, theme::INK), theme::INK);
        let all = if tapes.len() > shown { format!("ALL {} IN THE LIBRARY", tapes.len()) } else { "TO THE LIBRARY".to_string() };
        let g = p.layout_no_wrap(all, theme::display(14.0), theme::accent());
        let link = Rect::from_min_size(pos2(rect.right() - g.size().x, rect.top()), g.size());
        p.galley(link.min, g, theme::accent());
        if ui
            .interact(link.expand(6.0), ui.scope_id().with("to-library"), Sense::click())
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .clicked()
        {
            self.go(theme::Nav::Library, None);
        }
        // the board they stand on
        let board = Rect::from_min_max(pos2(rect.left(), rect.bottom() - 9.0), rect.max);
        fx::fill(&p, board, 3.0, theme::set().card_a, theme::set().card_b);
        p.hline(board.x_range(), board.top() + 0.5, Stroke::new(1.0, theme::rgba(255, 255, 255, 50)));
        let mut pick = None;
        for (i, at) in order.iter().take(shown).enumerate() {
            let tape = &tapes[*at];
            let l = &tape[self.side_up(tape)];
            let chosen = l.id == self.choice;
            let r = Rect::from_min_size(pos2(rect.left() + (each + gap) * i as f32, rect.top() + 26.0), vec2(each, high));
            let resp = ui.interact(r, ui.scope_id().with(("tape", l.id)), if busy { Sense::hover() } else { Sense::click() });
            let up = ui.ctx().animate_bool_with_time(resp.id.with("up"), resp.hovered() && !busy, 0.12);
            let (_, version) = deck::names(l.label);
            let seen = deck::Tape {
                name: deck::told_apart(l.label, &labels),
                version,
                side: if tape.len() > 1 { if l.id.ends_with("-x") { "X" } else { "S" } } else { "" },
                stripe: deck::stripe(l.id),
                turn: 0.3 + 1.1 * i as f32 + 1.4 * up,
                wound: 0.03,
                here: self.has(l),
            };
            let c = deck::cassette(&p, r.translate(vec2(0.0, 6.0 - 7.0 * up)), &seen, f);
            if chosen {
                fx::lit_edge(&p, c, 6.0, f, 1.0, true);
            }
            if resp.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(l.label).clicked() {
                pick = Some(l.id);
            }
        }
        if let Some(id) = pick {
            self.choose(id);
        }
    }

    /// The quick settings: a line of picks for each.
    fn quick(&mut self, ui: &mut egui::Ui, rect: Rect, busy: bool) {
        let p = ui.painter().with_clip_rect(rect.expand(1.0).intersect(ui.clip_rect()));
        p.rect_filled(rect, CornerRadius::same(14), theme::panel());
        fx::lit_edge(&p, rect, 14.0, fx::get(ui.ctx()), 0.1, false);
        p.galley(pos2(rect.left() + 18.0, rect.top() + 18.0), theme::spaced(&p, "QUICK SETTINGS", 14.0, theme::INK), theme::INK);
        let body = Rect::from_min_max(pos2(rect.left() + 18.0, rect.top() + 50.0), rect.max - vec2(14.0, 12.0));
        let larp = layers::larp_like(&self.choice);

        // each line in a place of its own: one that is too wide for a narrow window cannot push the others
        let mut n = 0;
        let mut console = None;
        if let Some((s, x, which)) = self.consoles() {
            if let Some(i) = quick_line(ui, body, n, "Console", |ui| {
                theme::picks(ui, "console", &["SERIES S", "SERIES X"], Some(which), !busy)
            }) {
                console = Some(if i == 0 { s } else { x });
            }
            n += 1;
        }
        let ini = self.ini.take();
        let mut set = None;
        match &ini {
            Some(f) => {
                for (key, name) in QUICK {
                    let Some(o) = f.get(key) else { continue };
                    let values: Vec<&String> = o.values.iter().filter(|v| *v != "default").collect();
                    let chosen = values.iter().position(|v| v.eq_ignore_ascii_case(&o.value));
                    // the full names where they fit beside the line's name, else the short ones, else a list
                    let room = body.width()
                        - ui.painter().layout_no_wrap(name.to_string(), theme::strong(13.0), theme::INK).size().x
                        - 14.0;
                    let texts = [false, true]
                        .into_iter()
                        .map(|tight| values.iter().map(|v| quick_text(v, tight)).collect::<Vec<String>>())
                        .find(|texts| theme::picks_width(ui, texts) <= room);
                    let picked = match texts {
                        Some(texts) => {
                            let refs: Vec<&str> = texts.iter().map(String::as_str).collect();
                            quick_line(ui, body, n, name, |ui| theme::picks(ui, key, &refs, chosen, !busy))
                        }
                        None => quick_line(ui, body, n, name, |ui| {
                            let mut picked = None;
                            ui.add_enabled_ui(!busy, |ui| {
                                egui::ComboBox::from_id_salt(("quick-list", key))
                                    .selected_text(shown(&o.value))
                                    .width(150.0)
                                    .show_ui(ui, |ui| {
                                        for (i, v) in values.iter().enumerate() {
                                            if ui.selectable_label(chosen == Some(i), shown(v)).clicked() && chosen != Some(i) {
                                                picked = Some(i);
                                            }
                                        }
                                    });
                            });
                            picked
                        }),
                    };
                    if let Some(i) = picked {
                        set = Some((key.to_string(), values[i].clone()));
                    }
                    n += 1;
                }
            }
            None => {
                let text = if larp { NO_FILE } else { NOT_LARP };
                p.galley(
                    pos2(body.left() + 2.0, body.top() + 35.0 * n as f32 + 6.0),
                    theme::wrapped(&p, text, theme::body(13.0), theme::MUTED, body.width() - 4.0, 4),
                    theme::MUTED,
                );
                n += 3;
            }
        }
        self.ini = ini;
        if larp {
            let texts: Vec<&str> = COUNTER.iter().map(|(_, t)| *t).collect();
            if let Some(i) = quick_line(ui, body, n, "FPS counter", |ui| {
                theme::picks(ui, "fps-counter", &texts, Some(self.counter_at()), !busy)
            }) {
                self.set_counter(i);
            }
        }
        if let Some((k, v)) = set {
            self.set_opt(&k, &v);
        }
        if let Some(id) = console {
            self.choose(&id);
        }
    }

    /// Four tiles under the shelf; a click on one goes to where it is set.
    fn tiles(&mut self, ui: &mut egui::Ui, layer: Option<&layers::Layer>, found: bool) {
        let w = ui.available_width();
        let cols = if w < 760.0 { 2 } else { 4 };
        let rows = 4 / cols;
        let (gap, high) = (12.0, 92.0);
        let (rect, _) = ui.allocate_exact_size(vec2(w, rows as f32 * (high + gap) - gap), Sense::hover());
        let each = (w - gap * (cols as f32 - 1.0)) / cols as f32;
        let cell = |i: usize| {
            Rect::from_min_size(
                pos2(rect.left() + (each + gap) * (i % cols) as f32, rect.top() + (high + gap) * (i / cols) as f32),
                vec2(each, high),
            )
        };

        let folder = if self.game_text.trim().is_empty() { "Click to pick it".to_string() } else { self.game_text.clone() };
        let (value, tone) = if found { ("FOUND", theme::SUCCESS) } else { ("MISSING", theme::WARN) };
        if theme::stat(ui, cell(0), "game", Sign::Folder, value, "Game folder", &folder, tone).clicked() {
            self.go(theme::Nav::Settings, Some(TAB_GAME));
        }

        let (name, state) = match layer {
            Some(l) if self.has(l) && crate::installs::is(l.id) => (l.label, "Your own install, used where it stands"),
            Some(l) if self.has(l) => (l.label, "On this PC and ready"),
            Some(l) if crate::installs::is(l.id) => (l.label, "Not where it was"),
            Some(l) if self.buildable() && layers::ready(l.id) => (l.label, "Downloads on your first Play"),
            Some(l) if self.buildable() => (l.label, "Builds on your first Play"),
            Some(l) => (l.label, "Not in this package"),
            None => ("None chosen", "Pick one in the Library"),
        };
        if theme::stat(ui, cell(1), "build", Sign::Cube, name, "Your build", state, Color32::WHITE).clicked() {
            self.go(theme::Nav::Library, None);
        }

        let (value, sub) = match self.last_session() {
            Some(s) => (format!("{:.0} FPS", s.median), format!("Usually {:.0} to {:.0}, {}", s.low, s.high, ago(s.when))),
            None => ("NOT YET".to_string(), "Play once: your real frame rate shows here".to_string()),
        };
        if theme::stat(ui, cell(2), "fps", Sign::Gauge, &value, "Frame rate, last session", &sub, theme::accent()).clicked() {
            self.go(theme::Nav::Settings, Some(TAB_PC));
        }

        let checks = self.checks(found);
        let (bad, warn) = (
            checks.iter().filter(|c| c.0 == theme::Tone::Bad).count(),
            checks.iter().filter(|c| c.0 == theme::Tone::Warn).count(),
        );
        let (value, tone) = match (bad, warn) {
            (0, 0) => ("ALL GOOD".to_string(), theme::SUCCESS),
            (0, n) => (format!("{n} TO KNOW"), theme::WARN),
            (n, _) => (format!("{n} TO FIX"), theme::ERROR),
        };
        let card = self.gpu.name.trim_start_matches("NVIDIA ").trim_start_matches("GeForce ").to_string();
        if theme::stat(ui, cell(3), "check", Sign::List, &value, "Check this PC", &card, tone).clicked() {
            self.open_check();
        }
    }

    /// The check of this PC, over the window: each thing a start needs, with what was found.
    pub(crate) fn check_dialog(&mut self, ctx: &egui::Context, found: bool) {
        let checks = self.checks(found);
        let came = fx::arrive(ctx, self.check_at, 0);
        let frame = egui::Frame::NONE
            .fill(theme::sheet())
            .stroke(Stroke::new(1.0, theme::with_alpha(theme::accent(), 70)))
            .corner_radius(CornerRadius::same(18))
            .inner_margin(egui::Margin::same(22));
        let mut close = false;
        let mut again = false;
        let shown =
            egui::Modal::new(egui::Id::unique("check-this-pc")).frame(frame).backdrop_color(theme::veil(came)).show(ctx, |ui| {
                ui.set_width(560.0);
                ui.set_opacity(came);
                ui.add_space((1.0 - came) * 14.0);
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("Check this PC").font(theme::script(30.0)).color(theme::INK));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        close |= theme::btn(ui, "CLOSE", vec2(84.0, 30.0), Kind::Plain, true).clicked();
                    });
                });
                note(
                    ui,
                    "What is red has to be fixed before you play. What is yellow is worth knowing; the game can still start.",
                );
                egui::ScrollArea::vertical()
                    .max_height((ctx.content_rect().height() - 270.0).clamp(180.0, 500.0))
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        for (i, (tone, name, detail)) in checks.iter().enumerate() {
                            fx::arriving(ui, self.check_at, i + 1, |ui| theme::check_row(ui, *tone, name, detail));
                        }
                    });
                ui.add_space(12.0);
                again = theme::btn(ui, "CHECK AGAIN", vec2(150.0, 34.0), Kind::Primary, true).clicked();
            });
        if again {
            self.open_check();
        } else if close || shown.should_close() {
            self.checking = false;
        }
    }

    /// The question before a new stable release is taken (offer.rs): what it is, what can go wrong, and three
    /// answers. Closing it (Esc, a click beside it) starts nothing.
    pub(crate) fn offer_dialog(&mut self, ctx: &egui::Context) {
        let Some(o) = self.offer.clone() else {
            return;
        };
        let came = fx::arrive(ctx, self.offer_at, 0);
        let frame = egui::Frame::NONE
            .fill(theme::sheet())
            .stroke(Stroke::new(1.0, theme::with_alpha(theme::gold(), 90)))
            .corner_radius(CornerRadius::same(18))
            .inner_margin(egui::Margin::same(22));
        let mut answer: Option<Option<bool>> = None;
        let shown = egui::Modal::new(egui::Id::unique("new-release")).frame(frame).backdrop_color(theme::veil(came)).show(ctx, |ui| {
            ui.set_width(600.0);
            ui.set_opacity(came);
            ui.add_space((1.0 - came) * 14.0);
            ui.label(egui::RichText::new("NEW STABLE RELEASE").font(theme::body(13.0)).color(theme::gold()));
            ui.label(egui::RichText::new(format!("{} is out", o.name)).font(theme::script(30.0)).color(theme::INK));
            note(ui, &format!("You play {} now. Do you want to update? PlayVice does not do it without your word.", o.from));
            ui.add_space(8.0);
            ui.label(egui::RichText::new("WHAT CAN GO WRONG").font(theme::body(13.0)).color(theme::WARN));
            for (i, (name, detail)) in offer::risks(o.fork).iter().enumerate() {
                fx::arriving(ui, self.offer_at, i + 1, |ui| theme::check_row(ui, theme::Tone::Warn, name, detail));
            }
            ui.add_space(14.0);
            ui.horizontal(|ui| {
                if theme::btn(ui, "UPDATE", vec2(150.0, 36.0), Kind::Primary, true).clicked() {
                    answer = Some(Some(true));
                }
                if theme::btn(ui, "NOT NOW", vec2(130.0, 36.0), Kind::Plain, true).clicked() {
                    answer = Some(None);
                }
                if theme::btn(ui, "SKIP THIS RELEASE", vec2(190.0, 36.0), Kind::Plain, true).clicked() {
                    answer = Some(Some(false));
                }
            });
            ui.add_space(6.0);
            let name = o.fork;
            let said = format!("NOT NOW and SKIP start the {name} you have. NOT NOW asks again the next time PlayVice starts; SKIP does not ask for this release again.");
            note(ui, &said);
        });
        if let Some(a) = answer {
            self.answer(a);
        } else if shown.should_close() {
            self.offer = None;
        }
    }

    /// The question about a save that is further on another build of this PC: Play asks it, and nothing is copied
    /// before the answer.
    pub(crate) fn save_dialog(&mut self, ctx: &egui::Context) {
        let Some(o) = self.save_offer.clone() else {
            return;
        };
        let came = fx::arrive(ctx, self.save_at, 0);
        let frame = egui::Frame::NONE
            .fill(theme::sheet())
            .stroke(Stroke::new(1.0, theme::with_alpha(theme::gold(), 90)))
            .corner_radius(CornerRadius::same(18))
            .inner_margin(egui::Margin::same(22));
        let mut answer = None;
        let shown = egui::Modal::new(egui::Id::unique("newer-save")).frame(frame).backdrop_color(theme::veil(came)).show(ctx, |ui| {
            ui.set_width(600.0);
            ui.set_opacity(came);
            ui.add_space((1.0 - came) * 14.0);
            // by its number (the bigger one, of two about as large), or by its folder (the clearly larger one)
            let larger = saves::smaller(&o.mine, &o.theirs);
            let kb = |m: &saves::Mark| m.bytes / 1024;
            ui.label(egui::RichText::new(if larger { "A LARGER SAVE IS ON THIS PC" } else { "A NEWER SAVE IS ON THIS PC" }).font(theme::body(13.0)).color(theme::gold()));
            ui.label(egui::RichText::new(format!("{} has it", o.from)).font(theme::script(if o.from.len() > 40 { 20.0 } else { 30.0 })).color(theme::INK));
            let why = if larger {
                "a saves folder grows as the game goes on, so the one that is clearly larger is further, whatever its number. A game that was begun again writes small saves under high numbers"
            } else {
                "every time the game saves, that number goes up, so of two saves about as large the higher one is further"
            };
            note(ui, &format!("You are about to play {}. Its save is number {} (folder {} KB), the one of {} number {} (folder {} KB): {why}.", o.to, o.mine.count, kb(&o.mine), o.from, o.theirs.count, kb(&o.theirs)));
            ui.add_space(8.0);
            let rows = [
                (theme::Tone::Good, "Nothing is thrown away".to_string(), format!("The save {} has now goes to its save-backups folder first (Saves, BACKUPS).", o.to)),
                (theme::Tone::Good, "The other build keeps its save".to_string(), "It is copied, not moved.".to_string()),
                (theme::Tone::Warn, "It may not load".to_string(), "A save made on a newer build is not sure to load on an older one. If it does not, the one from save-backups goes back with Saves, IMPORT.".to_string()),
            ];
            for (i, (tone, name, detail)) in rows.iter().enumerate() {
                fx::arriving(ui, self.save_at, i + 1, |ui| theme::check_row(ui, *tone, name, detail));
            }
            ui.add_space(14.0);
            ui.horizontal(|ui| {
                if theme::btn(ui, if larger { "USE THE LARGER" } else { "USE THE NEWEST" }, vec2(180.0, 36.0), Kind::Primary, true).clicked() {
                    answer = Some(crate::SaveAnswer::Use);
                }
                if theme::btn(ui, "KEEP THIS ONE", vec2(160.0, 36.0), Kind::Plain, true).clicked() {
                    answer = Some(crate::SaveAnswer::Keep);
                }
                if theme::btn(ui, "ALWAYS THE NEWEST", vec2(200.0, 36.0), Kind::Plain, true).clicked() {
                    answer = Some(crate::SaveAnswer::Always);
                }
            });
            ui.add_space(6.0);
            note(ui, "The game starts after each answer. KEEP does not ask about this save again. ALWAYS brings the newest save of another build along at every Play without asking (a larger save under a lower number, a backup or a copy is still asked about); the Saves tab has the switch.");
        });
        if let Some(a) = answer {
            self.answer_save(a);
        } else if shown.should_close() {
            self.save_offer = None;
        }
    }

    // --------------------------------------------------------------------------------------------- Library

    pub(crate) fn library_page(&mut self, ui: &mut egui::Ui, busy: bool, found: bool) {
        let since = self.shown_at;
        self.scroll("library").show(ui, |ui| {
            page_frame().show(ui, |ui| {
                fx::arriving(ui, since, 0, |ui| theme::heading(ui, "A WRAPPED TAPE IS FETCHED ON ITS FIRST PLAY", "Library"));
                ui.add_space(6.0);
                // first: a game that is on this PC already needs no build
                if self.takes_installs() {
                    fx::arriving(ui, since, 0, |ui| self.have_box(ui, busy));
                    ui.add_space(10.0);
                }
                let tapes = self.tapes();
                let gap = 16.0;
                let w = ui.available_width();
                let cols = if w < 780.0 { 1 } else { 2 };
                let each = (w - gap * (cols as f32 - 1.0)) / cols as f32;
                let count = tapes.len().div_ceil(cols);
                for (i, row) in tapes.chunks(cols).enumerate() {
                    fx::arriving(ui, since, i + 1, |ui| {
                        let (rect, _) = ui.allocate_exact_size(vec2(w, 172.0), Sense::hover());
                        for (k, tape) in row.iter().enumerate() {
                            let at = pos2(rect.left() + (each + gap) * k as f32, rect.top());
                            self.tape_card(ui, Rect::from_min_size(at, vec2(each, rect.height())), tape, busy, found);
                        }
                    });
                    ui.add_space(gap);
                }
                if self.buildable() {
                    ui.add_space(2.0);
                    fx::arriving(ui, since, count + 1, |ui| self.add_box(ui, busy));
                }
                ui.add_space(14.0);
                fx::arriving(ui, since, count + 2, |ui| self.shelf_tiles(ui));
                if let Some(l) = self.layers.iter().find(|l| l.id == self.choice).cloned() {
                    ui.add_space(16.0);
                    theme::caption(ui, &format!("ABOUT {}", l.label.to_uppercase()));
                    ui.add_space(6.0);
                    self.about(ui, &l);
                }
            });
        });
    }

    /// One build in the Library: its cassette (in its wrapper when it is not on this PC yet; a click on it plays), what
    /// it is, its two consoles, Play, and Uninstall (which asks once).
    fn tape_card(&mut self, ui: &mut egui::Ui, rect: Rect, tape: &[layers::Layer], busy: bool, found: bool) {
        let l = &tape[self.side_up(tape)];
        let chosen = self.choice == l.id;
        let present = self.has(l);
        let asking = self.confirm.as_deref() == Some(l.id);
        let refused = layers::refused(l.id, self.gpu.vendor).is_some();
        let can = !busy && found && !refused && (present || self.can_build(l));
        let id = ui.scope_id().with(("tape-card", l.id));
        let resp = ui.interact(rect, id, Sense::click());
        let hover = ui.ctx().animate_bool_with_time(id.with("hover"), resp.hovered(), 0.14);
        let f = fx::get(ui.ctx());
        let p = ui.painter().clone();
        fx::fill(&p, rect, 14.0, theme::set().card_a, theme::set().card_b);
        if let Some(at) = f.pointer.filter(|at| rect.contains(*at)) {
            fx::light(&p.with_clip_rect(rect.shrink(2.0)), at, 250.0, theme::with_alpha(theme::gold(), 16));
        }
        fx::lit_edge(&p, rect, 14.0, f, 0.1 + 0.5 * hover, chosen);

        // the cassette: it comes a little closer under the pointer, its reels turn, and it shows a Play sign
        let cover = Rect::from_min_size(rect.min + vec2(14.0, 16.0), vec2((rect.width() * 0.38).clamp(150.0, 218.0), 140.0));
        let cover_resp = ui.interact(cover, id.with("cover"), if can { Sense::click() } else { Sense::hover() });
        let near = ui.ctx().animate_bool_with_time(id.with("near"), can && cover_resp.hovered(), 0.16);
        let (name, version) = deck::names(l.label);
        let seen = deck::Tape {
            name,
            version: "",
            side: if tape.len() > 1 { if l.id.ends_with("-x") { "X" } else { "S" } } else { "" },
            stripe: deck::stripe(l.id),
            turn: 0.4 + 2.0 * near,
            wound: 0.04,
            here: present,
        };
        let c = deck::cassette(&p, fx::scaled(cover, 1.0 + 0.03 * near), &seen, f).center();
        if near > 0.0 {
            p.circle_filled(c, 23.0 * near, theme::berry());
            let ink = theme::with_alpha(theme::ON_ACCENT, (255.0 * near) as u8);
            theme::sign(&p, Sign::Play, c + vec2(1.0, 0.0), 16.0 * near, ink);
        }

        let left = cover.right() + 18.0;
        let right = rect.right() - 16.0;
        let text = p.with_clip_rect(Rect::from_min_max(rect.min, pos2(right, rect.bottom())).intersect(ui.clip_rect()));
        // its two consoles, at the upper right
        let mut name_room = right - left;
        let mut pick = None;
        if tape.len() > 1 {
            let wide = 76.0;
            let place = Rect::from_min_size(pos2(right - wide, rect.top() + 14.0), vec2(wide, 28.0));
            for (k, side) in tape.iter().enumerate() {
                let r = Rect::from_min_size(place.min + vec2(38.0 * k as f32, 0.0), vec2(38.0, 28.0));
                let on = side.id == l.id;
                let resp = ui.interact(r, id.with(("side", k)), Sense::click());
                let fill = if on { theme::berry() } else { theme::well() };
                p.rect_filled(
                    r.shrink(1.0),
                    CornerRadius::same(6),
                    theme::mix(fill, Color32::WHITE, if resp.hovered() { 0.10 } else { 0.0 }),
                );
                let word = if side.id.ends_with("-x") { "X" } else { "S" };
                let ink = if on { Color32::WHITE } else { theme::MUTED };
                p.text(r.center(), egui::Align2::CENTER_CENTER, word, theme::display(16.0), ink);
                let about = if word == "X" { "Series X: for 16 GB cards and more" } else { "Series S: for 6 to 12 GB cards" };
                if resp.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(about).clicked() {
                    pick = Some(side.id);
                }
            }
            name_room -= wide + 10.0;
        }
        let whole = if version.is_empty() { name.to_string() } else { format!("{name} {version}") };
        let g = theme::elided(&text, &whole, theme::strong(18.0), Color32::WHITE, name_room);
        text.galley(pos2(left, rect.top() + 15.0), g, Color32::WHITE);
        let room = right - left;
        if asking {
            let ask = if layers::ready(l.id) {
                "Delete this build's program? The next Play downloads it again. Saves and settings stay."
            } else {
                "Delete this build's program and its build files? The next Play builds it again. Saves and settings stay."
            };
            let g = theme::wrapped(&text, ask, theme::body(13.5), theme::INK, room, 3);
            text.galley(pos2(left, rect.top() + 46.0), g, theme::INK);
        } else {
            let g = theme::wrapped(&text, l.note, theme::body(12.5), theme::MUTED, room, 2);
            text.galley(pos2(left, rect.top() + 45.0), g, theme::MUTED);
            let mut chips = self.chips(l, present);
            if refused {
                chips.insert(0, ("NOT FOR THIS CARD".to_string(), theme::WARN));
            }
            if chosen {
                chips.insert(0, ("IN THE DECK".to_string(), theme::gold()));
            }
            if saves::has_saves(&saves::title_dir(&self.data_of(l.id))) {
                chips.push(("HAS SAVES".to_string(), theme::SUCCESS));
            }
            theme::chips(&text, pos2(left, rect.top() + 84.0), &chips);
        }
        let (bw, bh) = (((room - 10.0) * 0.5).min(130.0), 34.0);
        let b1 = Rect::from_min_size(pos2(left, rect.bottom() - 16.0 - bh), vec2(bw, bh));
        let b2 = b1.translate(vec2(bw + 10.0, 0.0));
        if let Some(side) = pick {
            self.choose(side);
            return;
        }

        if asking {
            if button_at(ui, b1, "DELETE", !busy, Kind::Danger) {
                self.confirm = None;
                self.have_at = None;
                let text = match layers::uninstall(&self.root, self.work_dir().as_deref(), l.id) {
                    Ok(0) => format!("Nothing of {} was on this PC.", l.label),
                    Ok(n) => format!(
                        "{} is uninstalled ({n} folder{} deleted). Play makes it ready again.",
                        l.label,
                        if n == 1 { "" } else { "s" }
                    ),
                    Err(e) => format!("Not uninstalled. {e}"),
                };
                self.say(text);
            }
            if button_at(ui, b2, "KEEP", true, Kind::Plain) {
                self.confirm = None;
            }
            return;
        }
        let mut play = button_at(ui, b1, "PLAY", can, if chosen { Kind::Primary } else { Kind::Plain });
        play |= can && cover_resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked();
        if play {
            self.choose(l.id);
            self.go(theme::Nav::Play, None);
            self.play();
        }
        // not for a build that came as a download: no script makes it again
        let own = crate::installs::of(&self.installs, l.id).filter(|_| crate::installs::is(l.id)).map(|a| a.found);
        let removable = present && self.can_build(l);
        if removable && button_at(ui, b2, "UNINSTALL", !busy, Kind::Plain) {
            self.confirm = Some(l.id.to_string());
        }
        // an install added by hand: out of the list again (its folder is never touched). One found by itself
        // stays for as long as it is on this PC.
        if own == Some(false) && button_at(ui, b2, "REMOVE", !busy, Kind::Plain) {
            self.forget_install(l.id);
            return;
        }
        if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
            self.choose(l.id);
        }
    }

    /// An install the player already has: a folder is picked, and it becomes a card that uses it where it stands.
    fn have_box(&mut self, ui: &mut egui::Ui, busy: bool) {
        let about = "LarpCity or Leila, already on this PC: PlayVice looks for it in the usual places at every start. Somewhere else? Pick its folder. It is played where it stands, with its pipelines, saves and settings (Leila on Leila's cards).";
        if dashed_tile(ui, busy, "ADD A GAME YOU ALREADY HAVE", about)
            && let Some(dir) = rfd::FileDialog::new().set_title("The folder of your LarpCity or Leila install").pick_folder()
        {
            self.add_install(&dir);
        }
    }

    /// A fork of one's own, by its address: closed, a tile with a dashed edge that runs under the pointer.
    fn add_box(&mut self, ui: &mut egui::Ui, busy: bool) {
        if !self.adding {
            if dashed_tile(
                ui,
                busy,
                "ADD A FORK OF YOUR OWN",
                "By its address: PlayVice downloads its source and builds it on your first Play.",
            ) {
                self.adding = true;
            }
            return;
        }
        group(ui, "ADD A FORK OF YOUR OWN", |ui| {
            let mut add = false;
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                let edit = egui::TextEdit::singleline(&mut self.fork_text)
                    .desired_width(ui.available_width() - 216.0)
                    .margin(egui::Margin::symmetric(12, 8))
                    .hint_text("https://github.com/someone/their-fork");
                let typed = ui.add_enabled(!busy, edit);
                let filled = !self.fork_text.trim().is_empty();
                add = filled && typed.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                add |= theme::btn(ui, "ADD", vec2(96.0, 34.0), Kind::Primary, !busy && filled).clicked();
                if theme::btn(ui, "CLOSE", vec2(96.0, 34.0), Kind::Plain, true).clicked() {
                    self.adding = false;
                }
            });
            ui.label(
                egui::RichText::new(
                    "It has to build like a VIctory fork. PlayVice downloads its source and builds it on your first Play.",
                )
                .font(theme::body(12.5))
                .color(theme::MUTED),
            );
            if add {
                self.add_fork();
                // added: the field is empty again and the fork chosen; not added: the box stays for another try
                self.adding = !self.fork_text.is_empty();
            }
        });
    }

    /// Three tiles under the shelf: PlayVice's folder, the check of this PC, the saves.
    fn shelf_tiles(&mut self, ui: &mut egui::Ui) {
        let w = ui.available_width();
        let gap = 12.0;
        let (rect, _) = ui.allocate_exact_size(vec2(w, 92.0), Sense::hover());
        let each = (w - gap * 2.0) / 3.0;
        let cell =
            |i: usize| Rect::from_min_size(pos2(rect.left() + (each + gap) * i as f32, rect.top()), vec2(each, rect.height()));
        if theme::stat(
            ui,
            cell(0),
            "folder",
            Sign::Folder,
            "OPEN",
            "PlayVice's folder",
            &self.root.display().to_string(),
            Color32::WHITE,
        )
        .clicked()
        {
            crate::open_folder(&self.root);
        }
        if theme::stat(
            ui,
            cell(1),
            "check",
            Sign::List,
            "CHECK",
            "This PC",
            "Card, memory, game folder, build, space",
            theme::accent(),
        )
        .clicked()
        {
            self.open_check();
        }
        if theme::stat(
            ui,
            cell(2),
            "saves",
            Sign::Disk,
            "SAVES",
            "Export and import",
            "Take them along to another build or PC",
            theme::gold(),
        )
        .clicked()
        {
            self.go(theme::Nav::Settings, Some(TAB_SAVES));
        }
    }

    // -------------------------------------------------------------------------------------------- Settings

    pub(crate) fn settings_page(&mut self, ui: &mut egui::Ui, busy: bool, found: bool) {
        page_frame().show(ui, |ui| {
            let label = self.layers.iter().find(|l| l.id == self.choice).map(|l| l.label.to_uppercase()).unwrap_or_default();
            theme::heading(ui, &label, "Settings");
            ui.add_space(6.0);
            let full = ui.available_rect_before_wrap();
            let nav = Rect::from_min_max(full.min, pos2(full.left() + 180.0, full.bottom()));
            let body = Rect::from_min_max(pos2(nav.right() + 22.0, full.top()), full.max);
            ui.allocate_rect(full, Sense::hover());

            let mut side = ui.new_child(UiBuilder::new().id_salt("sections").max_rect(nav).layout(Layout::top_down(Align::LEFT)));
            self.tab = self.tab.min(TABS.len() - 1);
            if let Some(i) = theme::nav_list(&mut side, nav.width(), &TABS, self.tab) {
                self.go(theme::Nav::Settings, Some(i));
            }

            let since = self.shown_at;
            let mut main = ui.new_child(UiBuilder::new().id_salt("section").max_rect(body).layout(Layout::top_down(Align::LEFT)));
            self.scroll(("settings", self.tab)).show(&mut main, |ui| {
                egui::Frame::NONE.inner_margin(egui::Margin { left: 0, right: 14, top: 8, bottom: 8 }).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    fx::arriving(ui, since, 1, |ui| match self.tab {
                        0 => self.graphics_tab(ui, busy),
                        1 => self.quality_tab(ui, busy),
                        2 => self.game_tab(ui, busy, found),
                        TAB_MODS => self.mods_tab(ui, busy),
                        4 => self.controls_tab(ui, busy),
                        TAB_PC => self.pc_tab(ui, busy),
                        TAB_SAVES => self.saves_tab(ui, busy),
                        _ => self.about_tab(ui, busy),
                    });
                });
            });
        });
    }

    /// The rows of some of the settings file's options, in groups; what was picked is written after.
    fn ini_rows(&mut self, ui: &mut egui::Ui, busy: bool, intro: &str, groups: &[(&str, Vec<String>)]) {
        let ini = self.ini.take();
        let mut set = None;
        match &ini {
            None => group(ui, "NOT YET", |ui| note(ui, if layers::larp_like(&self.choice) { NO_FILE } else { NOT_LARP })),
            Some(f) => {
                if !intro.is_empty() {
                    note(ui, intro);
                }
                for (title, keys) in groups {
                    let opts: Vec<&larpini::Opt> = keys.iter().filter_map(|k| f.get(k)).collect();
                    if opts.is_empty() {
                        continue;
                    }
                    group(ui, title, |ui| {
                        for o in opts {
                            if let Some(v) = opt_row(ui, o, !busy) {
                                set = Some((o.key.clone(), v));
                            }
                        }
                    });
                }
            }
        }
        self.ini = ini;
        if let Some((k, v)) = set {
            self.set_opt(&k, &v);
        }
    }

    fn graphics_tab(&mut self, ui: &mut egui::Ui, busy: bool) {
        let mut groups: Vec<(&str, Vec<String>)> =
            GROUPS.iter().map(|(t, keys)| (*t, keys.iter().map(|k| k.to_string()).collect())).collect();
        // what a later larp added to [picture]
        let known =
            |k: &str| GROUPS.iter().any(|(_, keys)| keys.contains(&k)) || GAME_KEYS.contains(&k) || CONTROL_KEYS.contains(&k);
        let more: Vec<String> = self
            .ini
            .iter()
            .flat_map(|f| &f.opts)
            .filter(|o| o.section == "picture" && !known(&o.key))
            .map(|o| o.key.clone())
            .collect();
        groups.push(("MORE", more));
        if layers::larp_like(&self.choice) {
            group(ui, "AS ITS MAKERS SET IT", |ui| {
                if let Some(path) = self.ini.as_ref().map(|f| f.path.clone()) {
                    let title = format!("{}'s own settings", makers::name(&self.choice));
                    let undo = makers::can_undo(&path);
                    let picked = theme::setting_row(ui, &title, makers::about(&self.choice), |ui| {
                        let to = theme::btn(ui, "USE", vec2(130.0, 32.0), Kind::Primary, !busy).clicked();
                        let back = undo && theme::btn(ui, "UNDO", vec2(90.0, 32.0), Kind::Plain, !busy).clicked();
                        (back || to).then_some(back)
                    });
                    if let Some(back) = picked {
                        self.makers_settings(back);
                    }
                }
                let about = "A build you play for the first time starts with its makers' settings (Leila's launcher values come at its second start). Off: PlayVice sets a frame cap of 60 and, on Linux with an NVIDIA card, DLSS on balanced, frame generation at 2x and Reflex on boost. Builds you have played keep what they have.";
                if let Some(on) = switch(ui, "New builds too", about, self.makers, !busy) {
                    self.makers = on;
                    self.cfg.set("makers", if on { "1" } else { "0" });
                }
            });
        }
        if layers::larp_like(&self.choice) && self.ini.is_some() {
            group(ui, "FOR THIS PC", |ui| {
                let about = "LarpCity keeps a table of the settings that players report work best on each kind of card, by its memory (6, 8, 12 or 16 GB). SHOW asks this build what the table says for your PC and how it differs from what is set now; nothing changes until you press APPLY. LarpCity 1.3.1 and later.";
                let can = !busy && self.layers.iter().any(|l| l.id == self.choice && self.has(l));
                if theme::setting_row(ui, "Recommended settings", about, |ui| {
                    theme::btn(ui, "SHOW", vec2(130.0, 32.0), Kind::Primary, can).clicked()
                }) {
                    self.recommend(false);
                }
                let said = self.recommended.lock().unwrap().clone().filter(|(card, _)| *card == self.choice);
                if let Some((_, text)) = said {
                    ui.add(
                        egui::Label::new(egui::RichText::new(&text).font(egui::FontId::monospace(12.5)).color(theme::MUTED))
                            .wrap(),
                    );
                    ui.add_space(6.0);
                    if text.contains("->") && theme::btn(ui, "APPLY", vec2(130.0, 32.0), Kind::Plain, can).clicked() {
                        self.recommend(true);
                    }
                }
            });
        }
        let intro = "These are larp's own settings, the same ones as its F10 menu in the game, kept in this build's settings.ini. A pick here writes that one line and leaves the rest of the file as it is. While a game runs they are locked: use F10 then.";
        self.ini_rows(ui, busy, intro, &groups);
    }

    fn quality_tab(&mut self, ui: &mut egui::Ui, busy: bool) {
        let keys: Vec<String> = self
            .ini
            .iter()
            .flat_map(|f| &f.opts)
            .filter(|o| !["picture", "controller"].contains(&o.section.as_str()))
            .map(|o| o.key.clone())
            .collect();
        let intro = "The title's own graphics options, which larp lists as untested: it passes them on, and not every one has been tried on a PC. DEFAULT leaves an option to the title.";
        self.ini_rows(ui, busy, intro, &[("THE TITLE'S OPTIONS (UNTESTED)", keys)]);
    }

    /// Where PlayVice keeps its files and where it downloads and builds, each with a way to put it on another drive.
    fn downloads_group(&mut self, ui: &mut egui::Ui, busy: bool) {
        let size = vec2(110.0, 32.0);
        let space = self.space();
        let gb = |bytes: u64| format!("{:.1} GB", bytes as f64 / (1u64 << 30) as f64);
        let place = |dir: &std::path::Path, free: Option<u64>, usual: bool| match free {
            Some(gib) => {
                format!("{}  ({gib} GB free on its drive{})", dir.display(), if usual { ", the usual place" } else { "" })
            }
            None => dir.display().to_string(),
        };
        let line = |ui: &mut egui::Ui, text: String, tight: bool| {
            ui.add(
                egui::Label::new(egui::RichText::new(text).font(theme::body(13.0)).color(if tight {
                    theme::WARN
                } else {
                    theme::INK
                }))
                .wrap(),
            );
        };
        let moved = self.root != self.base;
        let mut to_root: Option<Option<PathBuf>> = None;
        let mut to_work: Option<Option<PathBuf>> = None;
        let (mut delete_old, mut delete_leftovers) = (false, false);
        group(ui, "STORAGE", |ui| {
            let about = format!(
                "The game programs PlayVice built, your saves and settings, the caches and the logs{}. MOVE puts all of it in a folder on another drive and starts PlayVice again: nothing is lost and nothing is built again.{}",
                space.files.map(|b| format!(": {} now", gb(b))).unwrap_or_default(),
                if self.root_fixed { " Here PLAY_ROOT names the folder, so it is not moved from this window." } else { "" }
            );
            let can = !busy && !self.root_fixed;
            let (go, usual, open) = theme::setting_row(ui, "PlayVice's folder", &about, |ui| {
                let usual = moved && theme::btn(ui, "USUAL", size, Kind::Plain, can).clicked();
                (
                    theme::btn(ui, "MOVE", size, Kind::Primary, can).clicked(),
                    usual,
                    theme::btn(ui, "OPEN", size, Kind::Plain, true).clicked(),
                )
            });
            line(ui, place(&self.root, space.root_free, !moved), space.root_free.is_some_and(|g| g < 10));
            if go && let Some(to) = rfd::FileDialog::new().set_title("The folder PlayVice's files move to").pick_folder() {
                to_root = Some(Some(to));
            }
            if usual {
                to_root = Some(None);
            }
            if open {
                crate::open_folder(&self.root);
            }
            ui.add_space(6.0);

            let Some(dir) = self.work_dir() else { return };
            let about = format!(
                "Where PlayVice downloads the sources and builds the game programs: about {} GB with everything built{}. Unless you pick a folder it is on the drive PlayVice's folder is on. A change counts for what is downloaded from now on.",
                if self.os == Os::Linux { 25 } else { 20 },
                if self.os == Os::Linux { "" } else { ", with the Rust compiler and the packages it fetches" }
            );
            let (change, usual, open) = theme::setting_row(ui, "Download folder", &about, |ui| {
                let usual = self.work.is_some() && theme::btn(ui, "USUAL", size, Kind::Plain, !busy).clicked();
                (
                    theme::btn(ui, "CHANGE", size, Kind::Primary, !busy).clicked(),
                    usual,
                    theme::btn(ui, "OPEN", size, Kind::Plain, dir.is_dir()).clicked(),
                )
            });
            line(ui, place(&dir, space.work_free, self.work.is_none()), space.work_free.is_some_and(|g| g < 25));
            // what earlier builds left on the system drive, now that builds go elsewhere
            if let Some(old) = self.old_work() {
                ui.add_space(6.0);
                let asking = self.confirm.as_deref() == Some("old-work");
                let about = format!(
                    "{}{}. Earlier builds left it on the system drive; builds go to the folder above now, so nothing uses it. Deleting it frees the space and takes no game, save or setting away.",
                    old.display(),
                    space.old.map(|b| format!(": {}", gb(b))).unwrap_or_default()
                );
                let (delete, open) = theme::setting_row(ui, "Old downloads", &about, |ui| {
                    let delete = theme::btn(ui, if asking { "SURE?" } else { "DELETE" }, size, Kind::Danger, !busy).clicked();
                    (delete, theme::btn(ui, "OPEN", size, Kind::Plain, true).clicked())
                });
                if delete && asking {
                    self.confirm = None;
                    delete_old = true;
                } else if delete {
                    self.confirm = Some("old-work".to_string());
                }
                if open {
                    crate::open_folder(&old);
                }
            }
            let old = self.leftovers();
            if !old.is_empty() {
                ui.add_space(6.0);
                let asking = self.confirm.as_deref() == Some("leftovers");
                let names: Vec<_> = old.iter().filter_map(|d| d.file_name()).map(|n| n.to_string_lossy()).collect();
                let about = format!(
                    "Programs and sources of builds PlayVice no longer has: {}. Nothing uses them. Your saves and settings of those builds stay.",
                    names.join(", ")
                );
                if theme::setting_row(ui, "Older builds", &about, |ui| {
                    theme::btn(ui, if asking { "SURE?" } else { "DELETE" }, size, Kind::Danger, !busy).clicked()
                }) {
                    self.confirm = (!asking).then(|| "leftovers".to_string());
                    delete_leftovers = asking;
                }
            }
            if change
                && let Some(to) = rfd::FileDialog::new().set_title("The folder PlayVice downloads and builds in").pick_folder()
            {
                to_work = Some(Some(to));
            }
            if usual {
                to_work = Some(None);
            }
            if open {
                crate::open_folder(&dir);
            }
        });
        if let Some(to) = to_work {
            self.set_work(to.as_deref());
            self.space.lock().unwrap().at = None;
        }
        if let Some(to) = to_root {
            self.move_store(to.as_deref());
        }
        if delete_old && let Some(old) = self.old_work() {
            let name = old.display().to_string();
            self.delete_old(vec![old], name);
        }
        if delete_leftovers {
            self.delete_old(self.leftovers(), "the older builds".into());
        }
    }

    fn game_tab(&mut self, ui: &mut egui::Ui, busy: bool, found: bool) {
        self.game_panel(ui, busy, found);
        ui.add_space(12.0);
        if self.windows_parts() {
            self.tools_group(ui, busy);
        }
        self.heap_group(ui, busy);
        self.downloads_group(ui, busy);
        self.shaders_group(ui, busy);
        if layers::larp_like(&self.choice) && self.ini.is_some() {
            let keys = GAME_KEYS.iter().map(|k| k.to_string()).collect();
            self.ini_rows(ui, busy, "", &[("IN THE GAME", keys)]);
        }
        group(ui, "LARPCITY BUILDS", |ui| {
            let texts: Vec<&str> = COUNTER.iter().map(|(_, t)| *t).collect();
            if let Some(i) = theme::setting_row(ui, "FPS counter in the game", COUNTER_ABOUT, |ui| {
                theme::picks(ui, "fps-counter", &texts, Some(self.counter_at()), !busy)
            }) {
                self.set_counter(i);
            }
            let about = "For a card that is the limit, not for a strong one: the picture is rendered at a third of its size each way and textures are two levels coarser (larp's own performance preset). It costs picture, and it wins over the upscaler mode and texture detail set under Graphics. Series S is the profile for cards with 8 GB or less.";
            if let Some(on) = switch(ui, "Weak graphics card", about, self.weak, !busy) {
                self.weak = on;
                self.cfg.set("cnf_weak", if on { "1" } else { "0" });
            }
            if self.os == Os::Linux
                && let Some(on) = switch(ui, "Textures in lasting heaps", cnf::HEAPS_ABOUT, self.heaps, !busy)
            {
                self.heaps = on;
                self.cfg.set("cnf_heaps", if on { "1" } else { "0" });
            }
        });
    }

    /// The mods folder with a switch for each mod, and the chosen build's VISE (mods.rs).
    fn mods_tab(&mut self, ui: &mut egui::Ui, busy: bool) {
        if !layers::larp_like(&self.choice) {
            return group(ui, "MODS", |ui| {
                note(
                    ui,
                    "PlayVice manages the mods of LarpCity, Leila, VIctory Suspect and the Vodkas. This build loads mods its own way, if it does: its page says how.",
                )
            });
        }
        self.refresh_mods();
        let seen = std::mem::take(&mut self.mods_seen);
        let (label, key) = (makers::name(&self.choice), self.shared_name());
        let own = crate::installs::is(&self.choice);
        let size = vec2(110.0, 32.0);
        // what was clicked, done after the rows are drawn
        let mut done: Option<Result<(), String>> = None;
        let mut add = false;
        let mut open = None;
        group(ui, "MODS", |ui| {
            let about = if own {
                "They are in your install's own mods folder. Off: this install starts without them. VISE has a switch of its own."
            } else {
                "One mods folder for all your builds, and an update of a build leaves it alone. Off: this build starts without them. VISE has a switch of its own."
            };
            if let Some(on) = switch(ui, &format!("Mods in this build ({label})"), about, !self.mods_off.contains(&key), !busy) {
                if on {
                    self.mods_off.remove(&key)
                } else {
                    self.mods_off.insert(key.clone())
                };
                self.cfg.set("mods_off", &self.mods_off.iter().map(String::as_str).collect::<Vec<_>>().join(" "));
            }
            let drop = if self.os == Os::Windows { " Dropping them on this window works too." } else { "" };
            let about =
                format!("The .zip as you downloaded it, or a .dll or .asi. Most mods run on ViceHook: add its zip first.{drop}");
            (add, open) = theme::setting_row(ui, "Add mods", &about, |ui| {
                let folder = theme::btn(ui, "FOLDER", size, Kind::Plain, true).clicked();
                (theme::btn(ui, "ADD", size, Kind::Primary, !busy).clicked(), folder.then(|| self.mods_dir()))
            });
            let shut = if self.os == Os::Linux && self.sandbox {
                " The closed sandbox (Settings, This PC) is on: in it a mod reaches neither the network nor your home folder, so one that needs the internet does not work."
            } else {
                ""
            };
            note(
                ui,
                &format!("A mod is a program: it can do on this PC what you can. Add only what you trust, for story mode.{shut}"),
            );
        });
        group(ui, "YOUR MODS", |ui| {
            if seen.list.is_empty() && seen.scripts.is_empty() {
                note(ui, "None yet. ADD puts them here.");
            }
            for m in &seen.list {
                let stem = m.name.rsplit_once('.').map_or(m.name.as_str(), |(s, _)| s).to_lowercase();
                let last = match seen.said.get(&stem).filter(|_| m.on) {
                    Some(mods::Said::Loaded) => " Loaded at this build's last start.".to_string(),
                    Some(mods::Said::Failed(126)) => {
                        " Did not load at the last start: a file it needs is missing (often ViceHook).".to_string()
                    }
                    Some(mods::Said::Failed(code)) => format!(" Did not load at the last start (Windows error {code})."),
                    None => String::new(),
                };
                let state = if m.twice {
                    " In the folder twice, on and off: take one away in FOLDER."
                } else if m.hosted {
                    " ViceHook loads it; its log in FOLDER says how that went."
                } else {
                    ""
                };
                let about = format!("{} KB.{state}{last}", m.size.div_ceil(1024));
                if let Some(on) = switch(ui, &m.name, about.trim(), m.on, !busy && !m.twice) {
                    done = Some(mods::switch(m, on));
                }
            }
            for s in &seen.scripts {
                theme::setting_row(ui, s, "A script mod: ViceHook's menu in the game switches it.", |_| ());
            }
        });
        group(ui, "VISE", |ui| {
            let Some(v) = &seen.vise else {
                return note(
                    ui,
                    "Not in this build. VISE is another mod loader, with Luau scripts and packages. Get VISE-Runner-Bundle-...-windows-x64.zip from its own page (on Linux too) and ADD it above: it goes beside this build's program, and a new version of the build gets it back. Its menu and ViceHook's use the same key, so pick one of the two.",
                );
            };
            let about = if v.whole {
                "The loader with all of the below. It is beside this build's program and works for this build only."
            } else {
                "Its loader (xinput1_4.dll) is missing, there twice, or another mod's: ADD its bundle again, or look in FOLDER."
            };
            let (folder, flip) = theme::setting_row(ui, format!("VISE {}", v.version).trim(), about, |ui| {
                let flip = theme::toggle(ui, v.on, !busy && v.whole);
                (theme::btn(ui, "FOLDER", size, Kind::Plain, true).clicked(), flip)
            });
            if folder {
                open = Some(self.card_bin());
            }
            if flip {
                done = Some(mods::vise_switch(&self.card_bin(), !v.on));
            }
            for (title, parts) in v.parts.iter().filter(|(_, p)| !p.is_empty()) {
                ui.add_space(8.0);
                theme::caption(ui, title);
                for m in parts {
                    if let Some(on) = switch(
                        ui,
                        &m.name,
                        if m.twice { "There twice, on and off: take one away in FOLDER." } else { "" },
                        m.on,
                        !busy && v.on && !m.twice,
                    ) {
                        done = Some(mods::part_switch(m, on));
                    }
                }
            }
        });
        self.mods_seen = seen;
        if let Some(r) = done {
            self.mods_seen.at = None;
            if let Err(e) = r {
                self.say(format!("Not changed. {e}"));
            }
        }
        if let Some(dir) = open {
            crate::open_folder(&dir);
        }
        if add
            && let Some(files) =
                rfd::FileDialog::new().set_title("The mods to add").add_filter("Mods", &["zip", "dll", "asi"]).pick_files()
        {
            self.add_mods(&files);
        }
    }

    /// Windows: what a build needs, which of it is here, and the button that installs the rest.
    fn tools_group(&mut self, ui: &mut egui::Ui, busy: bool) {
        let seen = self.tools.lock().unwrap().clone();
        let mut get = None;
        group(ui, "BUILD TOOLS", |ui| {
            let Some(list) = seen else {
                note(ui, "Looking which tools are on this PC...");
                return;
            };
            let left: Vec<&'static crate::tools::Tool> = list.iter().filter(|(_, there)| !there).map(|(t, _)| *t).collect();
            let about = if left.is_empty() {
                "Everything a build needs is on this PC."
            } else {
                "Only Vodka 0.9.2, Vodka 0.9.0 and a fork of your own are built on your PC and need these; the other cards are downloads. INSTALL gets the missing ones from their makers with winget, Windows' own installer. Click Yes when Windows asks for permission."
            };
            if theme::setting_row(ui, if left.is_empty() { "Ready to build" } else { "Install what is missing" }, about, |ui| {
                !left.is_empty() && theme::btn(ui, "INSTALL", vec2(130.0, 32.0), Kind::Primary, !busy).clicked()
            }) {
                get = Some(left.clone());
            }
            for (tool, there) in &list {
                theme::setting_row(ui, tool.name, tool.about, |ui| {
                    let (text, tone) = if *there { ("INSTALLED", theme::SUCCESS) } else { ("MISSING", theme::WARN) };
                    ui.label(egui::RichText::new(text).font(theme::strong(13.5)).color(tone));
                });
            }
        });
        if let Some(list) = get {
            self.install_tools(list, false);
        }
    }

    /// The question of a Play whose build needs tools this PC does not have.
    pub(crate) fn tools_dialog(&mut self, ctx: &egui::Context, since: f64) {
        let Some(list) = self.tools_offer.clone() else { return };
        let came = fx::arrive(ctx, since, 0);
        let frame = egui::Frame::NONE
            .fill(theme::sheet())
            .stroke(Stroke::new(1.0, theme::with_alpha(theme::accent(), 70)))
            .corner_radius(CornerRadius::same(18))
            .inner_margin(egui::Margin::same(22));
        let mut answer = None;
        let shown = egui::Modal::new(egui::Id::unique("build-tools")).frame(frame).backdrop_color(theme::veil(came)).show(ctx, |ui| {
            ui.set_width(560.0);
            ui.set_opacity(came);
            ui.add_space((1.0 - came) * 14.0);
            ui.label(egui::RichText::new("First, a few tools").font(theme::script(30.0)).color(theme::INK));
            note(ui, "PlayVice builds this card on your PC, and for that these are missing. PlayVice can install them for you, once, from their makers.");
            for (i, tool) in list.iter().enumerate() {
                fx::arriving(ui, since, i + 1, |ui| theme::check_row(ui, theme::Tone::Warn, tool.name, tool.about));
            }
            ui.add_space(10.0);
            note(ui, "Click Yes when Windows asks for permission. When they are installed, the build starts by itself.");
            ui.horizontal(|ui| {
                if theme::btn(ui, "INSTALL AND PLAY", vec2(190.0, 36.0), Kind::Primary, true).clicked() {
                    answer = Some(true);
                }
                if theme::btn(ui, "NOT NOW", vec2(120.0, 36.0), Kind::Plain, true).clicked() {
                    answer = Some(false);
                }
            });
        });
        if answer == Some(true) {
            self.install_tools(list, true);
        } else if answer == Some(false) || shown.should_close() {
            self.tools_offer = None;
        }
    }

    /// Windows with an NVIDIA card: the driver setting without which the game can crash after its loading screen.
    fn heap_group(&mut self, ui: &mut egui::Ui, busy: bool) {
        let Some(set) = self.heap() else { return };
        let built = self.layers.iter().any(|l| l.id == self.choice && self.has(l));
        let mut go = false;
        group(ui, "NVIDIA", |ui| {
            let state = match &set {
                Some(_) => "Set by PlayVice for this build.",
                None if built => "Not set by PlayVice yet.",
                None => "This card is not built yet: press Play once first.",
            };
            let about = format!(
                "Gives this build more room for its shaders in NVIDIA's driver. Without it the game can crash after the loading screen (0x887A0005). Once is enough; click Yes when Windows asks for permission. {state}"
            );
            go = theme::setting_row(ui, "Shader heap", &about, |ui| {
                theme::btn(
                    ui,
                    if set.is_some() { "SET AGAIN" } else { "SET" },
                    vec2(130.0, 32.0),
                    if set.is_some() { Kind::Plain } else { Kind::Primary },
                    !busy && built,
                )
                .clicked()
            });
        });
        if go {
            self.set_heap();
        }
    }

    /// The compiled shaders of every card that has some, with their size, and a button that clears them.
    fn shaders_group(&mut self, ui: &mut egui::Ui, busy: bool) {
        let kept = self.space().shaders;
        if kept.is_empty() {
            return;
        }
        let mut clear = None;
        group(ui, "SHADERS", |ui| {
            note(
                ui,
                "What each card compiled for your graphics card. Clear them to free the space, or when the picture is broken after an update. The next start of that card makes them again, which takes 10 to 30 minutes. Your saves and settings stay.",
            );
            for k in &kept {
                let key = format!("shaders {}", k.folder);
                let asking = self.confirm.as_deref() == Some(key.as_str());
                let size = format!("{:.1} GB", k.bytes as f64 / (1u64 << 30) as f64);
                let clicked = theme::setting_row(ui, &k.label, &size, |ui| {
                    ui.push_id(&k.folder, |ui| {
                        theme::btn(ui, if asking { "SURE?" } else { "CLEAR" }, vec2(110.0, 32.0), Kind::Danger, !busy).clicked()
                    })
                    .inner
                });
                if clicked && asking {
                    self.confirm = None;
                    clear = Some((k.folder.clone(), k.label.clone()));
                } else if clicked {
                    self.confirm = Some(key);
                }
            }
        });
        if let Some((folder, label)) = clear {
            self.clear_shaders(&folder, &label);
        }
    }

    fn controls_tab(&mut self, ui: &mut egui::Ui, busy: bool) {
        if self.pad.1.elapsed() >= std::time::Duration::from_secs(1) {
            self.pad = (cnf::pad(), std::time::Instant::now());
        }
        group(ui, "CONTROLLER", |ui| {
            let about = match (self.prompts, self.pad.0) {
                (cnf::Prompts::Auto, Some(cnf::Pad::PlayStation)) => {
                    "A PlayStation controller is connected: the game shows PlayStation icons. They are chosen when the game starts, so connect the controller before Play."
                }
                (cnf::Prompts::Auto, Some(cnf::Pad::Other)) => {
                    "A controller is connected: the game shows Xbox icons. They are chosen when the game starts, so connect the controller before Play."
                }
                (cnf::Prompts::Auto, None) => {
                    "No controller is connected: the game shows keyboard keys. The icons are chosen when the game starts, so connect the controller before Play, or pick its icons here."
                }
                _ => "The game shows these icons whatever is connected.",
            };
            let names: Vec<&str> = cnf::Prompts::ALL.iter().map(|p| p.label()).collect();
            let before = cnf::Prompts::ALL.iter().position(|p| *p == self.prompts);
            if let Some(i) =
                theme::setting_row(ui, "Button icons", about, |ui| theme::picks(ui, "prompts", &names, before, !busy))
            {
                self.prompts = cnf::Prompts::ALL[i];
                self.cfg.set("cnf_prompts", self.prompts.key());
            }
            if self.os == Os::Linux
                && let Some(on) = switch(ui, "Touchpad click switches first person", cnf::TOUCHPAD_ABOUT, self.touchpad, !busy)
            {
                self.touchpad = on;
                self.cfg.set("cnf_touchpad", if on { "1" } else { "0" });
            }
        });
        if layers::larp_like(&self.choice) && self.ini.is_some() {
            // what each button does is a long list: after the rest
            let (buttons, pad): (Vec<String>, Vec<String>) = self
                .ini
                .iter()
                .flat_map(|f| &f.opts)
                .filter(|o| o.section == "controller")
                .map(|o| o.key.clone())
                .partition(|k| k.contains("_remap_") || k.contains("_edge_"));
            let keys = CONTROL_KEYS.iter().map(|k| k.to_string()).collect();
            let groups = [("IN THE GAME", keys), ("THE BUILD'S OWN CONTROLLER OPTIONS", pad), ("WHAT EACH BUTTON DOES", buttons)];
            self.ini_rows(ui, busy, "", &groups);
        }
    }

    /// This PC: what is in it, the frame rate the chosen build really ran at, the check, and how much of the PC a
    /// start takes.
    fn pc_tab(&mut self, ui: &mut egui::Ui, busy: bool) {
        const MEASURE_ABOUT: &str = "Starts the game (on Linux without a window, on Windows in one: leave it alone), loads the save its first menu offers, stands still for two minutes and stops: the same scene every time, with frame generation off and the frame cap at 60. Use it to compare two builds, or a setting before and after: measure each more than once, two runs of the same build can differ by a tenth. About four minutes; nothing else should be running.";
        // what is in it, as four cards
        let w = ui.available_width();
        let cols = if w < 560.0 { 1 } else { 2 };
        let (gap, high) = (12.0, 62.0);
        let rows = 4 / cols;
        let (rect, _) = ui.allocate_exact_size(vec2(w, rows as f32 * (high + gap) - gap), Sense::hover());
        let each = (w - gap * (cols as f32 - 1.0)) / cols as f32;
        let cell = |i: usize| {
            Rect::from_min_size(
                pos2(rect.left() + (each + gap) * (i % cols) as f32, rect.top() + (high + gap) * (i / cols) as f32),
                vec2(each, high),
            )
        };
        let cpu = if self.cpu.name.is_empty() { "Processor".to_string() } else { self.cpu.name.clone() };
        theme::spec(
            ui,
            cell(0),
            Sign::Chip,
            "PROCESSOR",
            &cpu,
            &format!("{} cores, {} threads", self.cpu.cores.len(), self.cpu.threads()),
        );
        let card_mem = self.gpu.mem_mib.map(|m| format!("{:.0} GB video memory", m as f64 / 1024.0)).unwrap_or_default();
        theme::spec(ui, cell(1), Sign::Screen, "GRAPHICS", &self.gpu.name, &card_mem);
        let ram = self
            .ram_kib
            .map(|kib| (kib as f64 / (1024.0 * 1024.0)).ceil() as u64)
            .map(|gb| format!("{} GB", gb + gb % 2))
            .unwrap_or_else(|| "Unknown".to_string());
        theme::spec(ui, cell(2), Sign::Memory, "MEMORY", &ram, "");
        let (system, with) = match (self.os, &self.proton) {
            (Os::Linux, Some(p)) => ("Linux", p.shown()),
            (Os::Linux, None) => ("Linux", "no Proton found".to_string()),
            _ => ("Windows", String::new()),
        };
        theme::spec(ui, cell(3), Sign::Gauge, "SYSTEM", system, &with);
        ui.add_space(14.0);

        let session = self.last_session();
        let live = self.live.filter(|_| busy);
        group(ui, "FRAME RATE", |ui| {
            match &session {
                Some(s) => {
                    let (word, grade) = s.grade();
                    let tone = [theme::ERROR, theme::WARN, theme::gold(), theme::SUCCESS, theme::SUCCESS][grade as usize];
                    let (head, _) = ui.allocate_exact_size(vec2(ui.available_width(), 66.0), Sense::hover());
                    let p = ui.painter();
                    let g = p.layout_no_wrap(format!("{:.0}", s.median), theme::display(64.0), Color32::WHITE);
                    let wide = g.size().x;
                    p.galley(pos2(head.left(), head.top() - 2.0), g, Color32::WHITE);
                    p.text(
                        pos2(head.left() + wide + 8.0, head.top() + 48.0),
                        egui::Align2::LEFT_BOTTOM,
                        "FPS",
                        theme::display(24.0),
                        theme::INK,
                    );
                    theme::chips(p, pos2(head.left() + wide + 56.0, head.top() + 22.0), &[(word.to_string(), tone)]);
                    p.text(
                        pos2(head.right(), head.top() + 22.0),
                        egui::Align2::RIGHT_CENTER,
                        format!("Measured on this PC, {}", ago(s.when)),
                        theme::body(13.0),
                        theme::MUTED,
                    );
                    let most = s.high.max(s.median).max(s.slow.unwrap_or(0.0));
                    theme::meter(ui, scale_top(most), s.low, s.high, s.median, s.slow);
                    let mut text = format!(
                        "Last session: usually {:.0} to {:.0} fps, over {:.0} minutes in the game.",
                        s.low,
                        s.high,
                        s.minutes().max(1.0)
                    );
                    if let Some(slow) = s.slow {
                        text.push_str(&format!(" The slowest frame in a hundred ran at {slow:.0} fps (the small mark)."));
                    }
                    if let Some(ms) = s.longest_ms {
                        text.push_str(&format!(" The longest wait between two frames was {ms:.0} ms."));
                    }
                    if let Some(cap) = self
                        .ini
                        .as_ref()
                        .and_then(|f| f.chosen("frame_rate"))
                        .and_then(|v| v.parse::<f32>().ok())
                        .filter(|cap| s.high >= cap - 0.6)
                    {
                        text.push_str(&format!(" It reached the frame cap of {cap:.0} that is set now (Graphics, Frame rate): with a higher cap it can go faster."));
                    }
                    note(ui, &text);
                }
                None => note(ui, "Play once: the frame rate this build really ran at shows here, with how steady it was."),
            }
            if let Some(w) = live {
                let mut text = format!("Now: {:.0} fps, {:.1} ms a frame", w.fps, w.ms);
                if let Some(slow) = w.slow_fps() {
                    text.push_str(&format!(", 1% low {slow:.0}"));
                }
                ui.label(egui::RichText::new(text).font(theme::strong(14.0)).color(theme::accent()));
                ui.add_space(6.0);
            }
            ui.add(egui::Label::new(egui::RichText::new(PERF_ABOUT).font(theme::body(12.5)).color(theme::FAINT)).wrap());
            ui.add_space(6.0);
            if layers::larp_like(&self.choice) || crate::installs::is(&self.choice) {
                let texts: Vec<&str> = COUNTER.iter().map(|(_, t)| *t).collect();
                if let Some(i) = theme::setting_row(ui, "FPS counter in the game", COUNTER_ABOUT, |ui| {
                    theme::picks(ui, "fps-counter-pc", &texts, Some(self.counter_at()), !busy)
                }) {
                    self.set_counter(i);
                }
            }
            if let Some(s) = &session
                && theme::setting_row(ui, "The log it was read from", &s.file.display().to_string(), |ui| {
                    theme::btn(ui, "OPEN FOLDER", vec2(130.0, 32.0), Kind::Plain, true).clicked()
                })
                && let Some(dir) = s.file.parent()
            {
                crate::open_folder(dir);
            }
        });
        if layers::larp_like(&self.choice) {
            group(ui, "MEASURE", |ui| {
                let can = !busy && self.exe.is_some() && self.layers.iter().any(|l| l.id == self.choice && self.has(l));
                if theme::setting_row(ui, "Measure this build", MEASURE_ABOUT, |ui| {
                    theme::btn(ui, "MEASURE", vec2(130.0, 32.0), Kind::Primary, can).clicked()
                }) {
                    self.measure();
                }
                let all = self.measured.lock().unwrap().clone();
                for m in all.iter().take(6) {
                    let when = std::time::UNIX_EPOCH + std::time::Duration::from_secs(m.when);
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new(format!("{:.1} fps", m.median)).font(theme::strong(14.0)).color(Color32::WHITE),
                        );
                        let slow = m.slow.map(|s| format!(", 1% low {s:.0}")).unwrap_or_default();
                        ui.label(
                            egui::RichText::new(format!(
                                "{}, usually {:.0} to {:.0}{slow}{}, {}",
                                m.label,
                                m.low,
                                m.high,
                                m.card_text(),
                                ago(when)
                            ))
                            .font(theme::body(13.0))
                            .color(theme::MUTED),
                        );
                    });
                }
                if all.len() > 6 {
                    note(ui, &format!("{} older ones are in data/measure.txt.", all.len() - 6));
                }
            });
        }
        group(ui, "CHECK", |ui| {
            if theme::setting_row(
                ui,
                "Check this PC",
                "The card, the memory, the game folder, the build, the free space and what the system needs for a start: each with what was found.",
                |ui| theme::btn(ui, "CHECK", vec2(130.0, 32.0), Kind::Primary, true).clicked(),
            ) {
                self.open_check();
            }
        });
        self.pc_panel(ui, busy);
    }

    /// A data folder's name as a player knows it: its build's, without the console.
    pub(crate) fn data_label(&self, folder: &str) -> String {
        self.layers
            .iter()
            .find(|l| self.folder_of(l.id) == folder)
            .map(|l| l.label.split(',').next().unwrap_or(l.label).to_string())
            .unwrap_or_else(|| folder.to_string())
    }

    /// The chosen build's saves: out to a folder, in from one, or over from another build.
    fn saves_tab(&mut self, ui: &mut egui::Ui, busy: bool) {
        let name = self.shared_name();
        let label = self.data_label(&name);
        let data = self.card_data();
        let title = saves::title_dir(&data);
        let backups = self.save_backups();
        let has = saves::has_saves(&title);
        let size = vec2(150.0, 32.0);
        let mut said = None;

        // the saves on this PC: read every two seconds, not at every frame
        if self.saves_seen.key != name || self.saves_seen.at.is_none_or(|t| t.elapsed() > std::time::Duration::from_secs(2)) {
            let mine = saves::mark(&title);
            let places = self.places();
            // the one save: the furthest of them all, with what it calls itself and when it was written
            let best = crate::follow::furthest(&places).map(|(p, m)| {
                let (told, at) = saves::told(&p.title).map_or((None, None), |(n, at)| (n, Some(at)));
                crate::OneSave { from: p.name.clone(), title: p.title.clone(), mark: m, told, at }
            });
            let others = places
                .into_iter()
                .filter(|p| p.title != title && saves::has_saves(&p.title))
                .map(|p| {
                    let m = saves::mark(&p.title);
                    let ahead = m.as_ref().is_some_and(|m| crate::follow::ahead(&p, m, mine.as_ref()));
                    (p.kept, (p.name, p.title, m, ahead))
                })
                .collect::<Vec<_>>();
            // the builds first, then what was kept or copied, the highest number first: every one of them, so
            // that a save an import replaced can be found and put back
            let (mut builds, mut kept): (Vec<_>, Vec<_>) = others.into_iter().partition(|(kept, _)| !kept);
            kept.sort_by_key(|(_, (_, _, m, _))| std::cmp::Reverse(m.map(|m| m.count)));
            builds.extend(kept);
            let others = builds.into_iter().map(|(_, o)| o).collect();
            self.saves_seen = crate::SavesSeen { at: Some(std::time::Instant::now()), key: name.clone(), mine, best, others };
        }
        let mine = self.saves_seen.mine;
        let best = self.saves_seen.best.clone();
        let others = self.saves_seen.others.clone();

        note(
            ui,
            "PlayVice keeps one save for you: the one on this PC with the biggest save number, and of equal numbers the largest saves folder. Whatever card you press Play on starts with it, and what that card had before goes to a backup first, so nothing is lost.",
        );
        group(ui, "YOUR SAVE", |ui| {
            match &best {
                Some(b) => {
                    let head = b.told.clone().unwrap_or_else(|| "Your save".to_string());
                    ui.add(egui::Label::new(egui::RichText::new(head).font(theme::body(17.0)).color(theme::INK)).wrap());
                    let when = b.at.map(|at| format!(", last played {}", saves::ago(at))).unwrap_or_default();
                    let facts = format!("Save number {}, folder {} KB{when}, on {}.", b.mark.count, b.mark.bytes / 1024, b.from);
                    ui.add(egui::Label::new(egui::RichText::new(facts).font(theme::body(13.5)).color(theme::MUTED)).wrap());
                    let (state, tone) = if b.title == title {
                        (format!("{label} has it."), theme::SUCCESS)
                    } else if self.follow == crate::follow::Mode::Never {
                        (
                            match mine {
                                Some(m) => {
                                    format!("{label} keeps its own save (number {}), because At Play is on NEVER.", m.count)
                                }
                                None => format!("{label} starts without a save, because At Play is on NEVER."),
                            },
                            theme::MUTED,
                        )
                    } else {
                        (format!("{label} gets it when you press Play."), theme::gold())
                    };
                    ui.add(egui::Label::new(egui::RichText::new(state).font(theme::body(13.5)).color(tone)).wrap());
                }
                None => {
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new("No save on this PC yet. It shows here after your first session.")
                                .font(theme::body(13.5))
                                .color(theme::MUTED),
                        )
                        .wrap(),
                    );
                }
            }
            ui.add_space(4.0);
            let about = "Brings a save from somewhere else into this card. IMPORT: any folder with saves in it (an export, a backup, the folder of another PlayVice, LarpCity or Leila); the furthest save in it is taken. LEILA FILE: the leila-saves.zip that Leila's launcher exports.";
            let (folder, file) = theme::setting_row(ui, "Bring a save in", about, |ui| {
                let file = theme::btn(ui, "LEILA FILE", size, Kind::Plain, !busy).clicked();
                (theme::btn(ui, "IMPORT", size, Kind::Plain, !busy).clicked(), file)
            });
            if folder && let Some(dir) = rfd::FileDialog::new().set_title("The folder with the saves to bring in").pick_folder() {
                said = Some(match saves::find(&dir) {
                        None => "No saves in that folder or in the folders in it. For the leila-saves.zip of Leila's launcher, use LEILA FILE.".to_string(),
                        Some(from) => match saves::mark(&from) {
                            Some(m) => format!("{} They are the ones in {} (save number {}, folder {} KB).", said_of(saves::import(&from, &title, &backups)), from.display(), m.count, m.bytes / 1024),
                            None => said_of(saves::import(&from, &title, &backups)),
                        },
                    });
            }
            if file
                && let Some(zip) = rfd::FileDialog::new()
                    .set_title("The saves file Leila's launcher exported")
                    .add_filter("Leila saves", &["zip"])
                    .pick_file()
            {
                said = Some(said_of(saves::import_file(&zip, &title, &backups)));
            }
            let (export, open) = theme::setting_row(
                ui,
                "Take it along",
                &format!(
                    "EXPORT copies the saves and settings of {label} into a new folder where you say; nothing here changes. FOLDER opens where they are."
                ),
                |ui| {
                    let open = theme::btn(ui, "FOLDER", size, Kind::Plain, true).clicked();
                    (theme::btn(ui, "EXPORT", size, Kind::Plain, has).clicked(), open)
                },
            );
            if export && let Some(dir) = rfd::FileDialog::new().set_title("Where the copy of your saves goes").pick_folder() {
                said = Some(match saves::export(&title, &dir, &name) {
                    Ok(out) => format!("Saves exported to {}.", out.display()),
                    Err(e) => format!("Not exported. {e}"),
                });
            }
            if open {
                crate::open_folder(&title);
            }
        });
        if let Some(place) = self.copies.clone() {
            group(ui, "SAFE COPIES", |ui| {
                let last = crate::copies::all(&place).into_iter().filter(|(folder, _, _)| *folder == name).count();
                let state = match (self.shared.lock().unwrap().copies_note.clone(), last) {
                    (Some(Err(e)), _) => format!("The last look failed: {e}"),
                    (_, 0) => format!("None of {label} yet."),
                    (_, 1) => format!("One of {label} now."),
                    (_, n) => format!("{n} of {label} now."),
                };
                let about = format!(
                    "PlayVice copies your saves to a folder outside its own, at every start and after every game when they changed. They stay when PlayVice's folder is deleted, and a PlayVice that starts from nothing takes your furthest one. It keeps the newest five of each card, and always the furthest. {state}"
                );
                if theme::setting_row(ui, "Kept outside PlayVice", &about, |ui| {
                    theme::btn(ui, "OPEN", size, Kind::Plain, true).clicked()
                }) {
                    crate::open_folder(&place);
                }
                ui.add(
                    egui::Label::new(egui::RichText::new(place.display().to_string()).font(theme::body(13.0)).color(theme::INK))
                        .wrap(),
                );
            });
        }
        group(ui, "AT PLAY", |ui| {
            let about = "ALWAYS: every card starts with your furthest save. ASK: Play asks first. NEVER: every card keeps to its own save. A backup or a copy never takes a save's place without asking.";
            let picked = theme::setting_row(ui, "Your save comes along", about, |ui| {
                let mut picked = None;
                for (mode, text) in [
                    (crate::follow::Mode::Never, "NEVER"),
                    (crate::follow::Mode::Ask, "ASK"),
                    (crate::follow::Mode::Always, "ALWAYS"),
                ] {
                    if theme::btn(
                        ui,
                        text,
                        vec2(92.0, 32.0),
                        if self.follow == mode { Kind::Primary } else { Kind::Plain },
                        !busy,
                    )
                    .clicked()
                    {
                        picked = Some(mode);
                    }
                }
                picked
            });
            if let Some(mode) = picked {
                self.follow = mode;
                self.cfg.set("save_follow", mode.key());
            }
        });

        // everything else with a save on this PC: what the other cards have, and what an import or a Play replaced
        // (save-backups). Closed until asked for: it is only needed to go back to an older save.
        if !others.is_empty() {
            group(ui, "OLDER SAVES AND BACKUPS", |ui| {
                let count = others.len();
                let about = format!(
                    "{count} other save{} on this PC: what the other cards have, and the backups PlayVice made before it replaced one. You only need them to go back to an older save.",
                    if count == 1 { " is" } else { "s are" }
                );
                let (show, kept) = theme::setting_row(ui, "Kept, not in the way", &about, |ui| {
                    let kept = theme::btn(ui, "BACKUPS", size, Kind::Plain, backups.is_dir()).clicked();
                    (theme::btn(ui, if self.saves_all { "HIDE" } else { "SHOW" }, size, Kind::Plain, true).clicked(), kept)
                });
                if show {
                    self.saves_all = !self.saves_all;
                }
                if kept {
                    crate::open_folder(&backups);
                }
                if self.saves_all {
                    for (from, dir, theirs, ahead) in &others {
                        let far = match theirs {
                            Some(m) if *ahead => {
                                format!("Save number {}, folder {} KB: further than this card's.", m.count, m.bytes / 1024)
                            }
                            Some(m) if Some(*m) == mine => {
                                format!("Save number {}, folder {} KB: the same as this card's.", m.count, m.bytes / 1024)
                            }
                            Some(m) => {
                                format!("Save number {}, folder {} KB: not as far as this card's.", m.count, m.bytes / 1024)
                            }
                            None => "A profile, no save of the game.".to_string(),
                        };
                        let about = format!(
                            "{far} COPY HERE puts it in this card's place; {label}'s own go to its backups first, and the other keeps its saves."
                        );
                        if theme::setting_row(ui, from, &about, |ui| {
                            ui.push_id(dir, |ui| theme::btn(ui, "COPY HERE", size, Kind::Plain, !busy).clicked()).inner
                        }) {
                            said = Some(bring(dir, &title, &backups));
                        }
                    }
                }
            });
        }
        if let Some(text) = said {
            self.saves_seen.at = None;
            self.say(text);
        }
    }

    fn about_tab(&mut self, ui: &mut egui::Ui, busy: bool) {
        group(ui, "PLAYVICE", |ui| {
            let line = |ui: &mut egui::Ui, name: &str, value: String| {
                theme::setting_row(ui, name, "", |ui| {
                    ui.add(egui::Label::new(egui::RichText::new(value).font(theme::body(13.5)).color(theme::MUTED)).truncate());
                });
            };
            line(ui, "Version", crate::update::VERSION.to_string());
            let (updated, said) = {
                let s = self.shared.lock().unwrap();
                (s.updated.clone(), s.update_note.clone().unwrap_or_default())
            };
            let from = match &self.update_from {
                Some(from) => format!("A start looks for a newer PlayVice at {from}. {said}"),
                None => "No update address is set (update= in data/play.cfg): this PlayVice stays as it is.".to_string(),
            };
            match updated {
                Some(version) => {
                    let about = format!("PlayVice {version} is installed and runs from the next start.");
                    if theme::setting_row(ui, "Updates", &about, |ui| {
                        theme::btn(ui, "RESTART", vec2(110.0, 32.0), Kind::Primary, !busy).clicked()
                    }) {
                        self.restart();
                    }
                }
                None => theme::setting_row(ui, "Updates", &from, |_| ()),
            }
            for fork in crate::leila::LINES {
                let name = fork.name;
                let looked = self
                    .shared
                    .lock()
                    .unwrap()
                    .fork_notes
                    .iter()
                    .find(|(key, _)| *key == fork.key)
                    .map(|(_, said)| said.clone())
                    .unwrap_or_else(|| "Not looked yet.".to_string());
                theme::setting_row(
                    ui,
                    &format!("{name} releases"),
                    &format!(
                        "A start asks {name}'s repository for a release after the one {name}'s card is at. It is your choice: Play asks once and says what can go wrong; after a yes it is downloaded from its makers, and a download that fails keeps the {name} that is here. {looked}"
                    ),
                    |_| (),
                );
            }
            line(ui, "System", self.pc_line());
            let scripts =
                self.source.as_ref().map(|s| s.display().to_string()).unwrap_or_else(|| "none: builds are off".to_string());
            line(ui, "Build scripts", scripts);
            let open = theme::setting_row(ui, "PlayVice's folder", &self.root.display().to_string(), |ui| {
                theme::btn(ui, "OPEN", vec2(110.0, 32.0), Kind::Plain, true).clicked()
            });
            if open {
                crate::open_folder(&self.root);
            }
        });
        group(ui, "WHILE YOU PLAY", |ui| {
            let about = "PlayVice's window closes when the game starts and opens again when the game ends. Off: the window stays, with Stop, the log and the frame rate while you play.";
            if let Some(on) = switch(ui, "Close while playing", about, self.away, !busy) {
                self.away = on;
                self.cfg.set("close_playing", if on { "1" } else { "0" });
            }
        });
        group(ui, "LOOK", |ui| {
            let about = "The reels, the needle, the lamps, and a page's parts coming in one after the other. Off: everything stands still, and the window draws only when something changes.";
            if let Some(on) = switch(ui, "Motion", about, self.motion, true) {
                self.motion = on;
                self.cfg.set("motion", if on { "1" } else { "0" });
            }
            let names: Vec<&str> = theme::PALETTES.iter().map(|s| s.name).collect();
            if let Some(i) = theme::setting_row(ui, "Colours", "The deck's front, the cabinet, the lamps and the keys.", |ui| {
                theme::picks(ui, "look-colours", &names, Some(self.colours), true)
            }) {
                self.colours = theme::set_palette(theme::PALETTES[i].key);
                self.cfg.set("colours", theme::PALETTES[i].key);
                theme::dress(ui.ctx());
            }
            let sizes: Vec<String> = SIZES.iter().map(|z| format!("{z}%")).collect();
            let texts: Vec<&str> = sizes.iter().map(String::as_str).collect();
            if let Some(i) = theme::setting_row(
                ui,
                "Size",
                "How large everything in the window is drawn: smaller for a small screen, larger to read it from the couch.",
                |ui| theme::picks(ui, "look-size", &texts, SIZES.iter().position(|z| *z == self.zoom), true),
            ) {
                self.zoom = SIZES[i];
                self.cfg.set("size", &SIZES[i].to_string());
            }
        });
        group(ui, "CREDITS", |ui| {
            note(
                ui,
                "PlayVice starts LarpCity builds; larp is its makers' work, and the game is your own copy. What the window offers follows Leila, tshadofr's launcher for Windows; its look and how it moves are PlayVice's own. Type: Michroma, Covered By Your Grace, Barlow and Barlow Condensed (SIL Open Font License).",
            );
        });
    }
}

/// LOOK, Size: the sizes the window can be drawn at, in percent.
pub(crate) const SIZES: [u32; 4] = [85, 100, 115, 130];

/// An import's outcome as the status line says it.
fn bring(from: &std::path::Path, title: &std::path::Path, backups: &std::path::Path) -> String {
    said_of(saves::import(from, title, backups))
}

fn said_of(done: Result<Option<std::path::PathBuf>, String>) -> String {
    match done {
        Ok(Some(kept)) => format!("Saves imported. The ones this build had are kept in {}.", kept.display()),
        Ok(None) => "Saves imported.".to_string(),
        Err(e) => format!("Not imported. {e}"),
    }
}

/// A tile with a dashed edge that runs under the pointer: something to add. True when it is clicked.
fn dashed_tile(ui: &mut egui::Ui, busy: bool, title: &str, about: &str) -> bool {
    let (rect, resp) =
        ui.allocate_exact_size(vec2(ui.available_width(), 62.0), if busy { Sense::hover() } else { Sense::click() });
    let hover = ui.ctx().animate_bool_with_time(resp.id.with("hover"), !busy && resp.hovered(), 0.14);
    let f = fx::get(ui.ctx());
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::same(14), theme::rgba(255, 255, 255, (6.0 + 10.0 * hover) as u8));
    let r = rect.shrink(1.0);
    let path = [r.left_top(), r.right_top(), r.right_bottom(), r.left_bottom(), r.left_top()];
    let run = if f.moving { (f.t * 26.0 * hover as f64) as f32 } else { 0.0 };
    p.extend(Shape::dashed_line_with_offset(
        &path,
        Stroke::new(1.3, theme::mix(theme::rgba(255, 255, 255, 60), theme::accent(), hover)),
        &[9.0],
        &[7.0],
        run.rem_euclid(16.0),
    ));
    let c = pos2(rect.left() + 36.0, rect.center().y);
    p.circle_stroke(c, 15.0, Stroke::new(1.3, theme::mix(theme::MUTED, theme::accent(), hover)));
    theme::sign(p, Sign::Plus, c, 13.0, theme::mix(theme::MUTED, theme::accent(), hover));
    p.text(
        pos2(rect.left() + 66.0, rect.center().y - 9.0),
        egui::Align2::LEFT_CENTER,
        title,
        theme::display(17.0),
        theme::mix(theme::INK, Color32::WHITE, hover),
    );
    let room = rect.right() - 16.0 - (rect.left() + 66.0);
    let text = p.with_clip_rect(rect.intersect(ui.clip_rect()));
    text.galley(
        pos2(rect.left() + 66.0, rect.center().y + 3.0),
        theme::elided(&text, about, theme::body(12.5), theme::FAINT, room),
        theme::FAINT,
    );
    if hover > 0.0 && f.moving {
        ui.ctx().request_repaint();
    }
    resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_scale_holds_the_rate_it_is_for() {
        assert_eq!(scale_top(22.0), 30.0);
        assert_eq!(scale_top(58.0), 60.0);
        assert_eq!(scale_top(60.2), 60.0);
        assert_eq!(scale_top(61.0), 90.0);
        assert_eq!(scale_top(144.0), 180.0);
        assert_eq!(scale_top(900.0), 480.0);
    }
}
