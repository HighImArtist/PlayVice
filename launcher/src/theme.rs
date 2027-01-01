//! The look: a tape deck. The window is its cabinet, the Play page its metal front with the chosen build as the
//! cassette in it, the Library the shelf with the other tapes (deck.rs draws those pictures, fx.rs what moves). Here
//! are the colours, the fonts and the widgets.
//! What the window has is what Leila's launcher has (github.com/tshadofr/Leila, GPL-3.0-or-later: three pages, cards
//! with a lit edge, quick settings, rows of picks); how it looks and moves is PlayVice's own.
//! All drawn here (no pictures, nothing of the game's own art); the fonts are open ones in assets/ (SIL Open Font
//! License: Michroma, Covered By Your Grace, Barlow and Barlow Condensed).

use eframe::egui::text::{LayoutJob, TextFormat, TextWrapping};
use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontFamily, FontId, Painter, Pos2, Rect, Sense, Shape, Stroke, StrokeKind, Vec2,
    epaint::Mesh, pos2, vec2,
};
use std::sync::Arc;

use crate::fx;

/// A set of colours the player picks (Settings, About, LOOK; colours= of data/play.cfg).
pub struct Set {
    pub key: &'static str,
    pub name: &'static str,
    /// What a figure is and what can be clicked; lamp light; what is on and what starts something, from its light to
    /// its deep end.
    pub accent: Color32,
    pub gold: Color32,
    pub berry: Color32,
    pub ember: Color32,
    /// The cabinet, from the window's top to its foot.
    pub sky: [Color32; 3],
    /// The deck's metal front, from its top left to its bottom right, and what is printed on it.
    pub plate_a: Color32,
    pub plate_b: Color32,
    pub print: Color32,
    /// The surfaces: a panel, a field sunk into it, a card from its top left to its bottom right.
    pub panel: Color32,
    pub well: Color32,
    pub card_a: Color32,
    pub card_b: Color32,
}

pub static PALETTES: [Set; 4] = [
    Set {
        key: "silver",
        name: "SILVER FACE",
        accent: Color32::from_rgb(0xf2, 0xd9, 0xa6),
        gold: Color32::from_rgb(0xff, 0xb5, 0x4a),
        berry: Color32::from_rgb(0xe2, 0x55, 0x2b),
        ember: Color32::from_rgb(0xb8, 0x3c, 0x18),
        sky: [Color32::from_rgb(0x2b, 0x28, 0x26), Color32::from_rgb(0x1f, 0x1d, 0x1b), Color32::from_rgb(0x15, 0x13, 0x12)],
        plate_a: Color32::from_rgb(0xe4, 0xdc, 0xcc),
        plate_b: Color32::from_rgb(0xb9, 0xb0, 0xa0),
        print: Color32::from_rgb(0x2a, 0x24, 0x21),
        panel: Color32::from_rgb(0x2d, 0x2a, 0x28),
        well: Color32::from_rgb(0x16, 0x14, 0x13),
        card_a: Color32::from_rgb(0x34, 0x30, 0x2d),
        card_b: Color32::from_rgb(0x24, 0x21, 0x20),
    },
    Set {
        key: "black",
        name: "BLACK FACE",
        accent: Color32::from_rgb(0x9f, 0xd8, 0xd0),
        gold: Color32::from_rgb(0xff, 0xbf, 0x5f),
        berry: Color32::from_rgb(0x1f, 0x8f, 0x86),
        ember: Color32::from_rgb(0x15, 0x6b, 0x65),
        sky: [Color32::from_rgb(0x20, 0x26, 0x2a), Color32::from_rgb(0x16, 0x1a, 0x1d), Color32::from_rgb(0x0d, 0x10, 0x12)],
        plate_a: Color32::from_rgb(0x3b, 0x40, 0x44),
        plate_b: Color32::from_rgb(0x23, 0x27, 0x2a),
        print: Color32::from_rgb(0xec, 0xe6, 0xd8),
        panel: Color32::from_rgb(0x22, 0x28, 0x2c),
        well: Color32::from_rgb(0x0e, 0x11, 0x13),
        card_a: Color32::from_rgb(0x2a, 0x31, 0x35),
        card_b: Color32::from_rgb(0x19, 0x1e, 0x21),
    },
    Set {
        key: "walnut",
        name: "WALNUT",
        accent: Color32::from_rgb(0xff, 0xd5, 0x9a),
        gold: Color32::from_rgb(0xff, 0xc8, 0x60),
        berry: Color32::from_rgb(0x2f, 0x7d, 0x5b),
        ember: Color32::from_rgb(0x20, 0x5c, 0x43),
        sky: [Color32::from_rgb(0x4a, 0x2f, 0x1f), Color32::from_rgb(0x33, 0x20, 0x0f), Color32::from_rgb(0x21, 0x14, 0x08)],
        plate_a: Color32::from_rgb(0xd8, 0xab, 0x74),
        plate_b: Color32::from_rgb(0xa8, 0x77, 0x47),
        print: Color32::from_rgb(0x2b, 0x17, 0x0a),
        panel: Color32::from_rgb(0x3c, 0x27, 0x18),
        well: Color32::from_rgb(0x1e, 0x12, 0x08),
        card_a: Color32::from_rgb(0x4a, 0x31, 0x20),
        card_b: Color32::from_rgb(0x2f, 0x1e, 0x12),
    },
    Set {
        key: "harbour",
        name: "HARBOUR",
        accent: Color32::from_rgb(0xbf, 0xe3, 0xf2),
        gold: Color32::from_rgb(0xff, 0xd1, 0x66),
        berry: Color32::from_rgb(0xd8, 0x47, 0x2f),
        ember: Color32::from_rgb(0xa9, 0x32, 0x20),
        sky: [Color32::from_rgb(0x1d, 0x41, 0x52), Color32::from_rgb(0x13, 0x30, 0x3e), Color32::from_rgb(0x0b, 0x1f, 0x29)],
        plate_a: Color32::from_rgb(0xec, 0xe5, 0xd5),
        plate_b: Color32::from_rgb(0xc5, 0xbd, 0xa9),
        print: Color32::from_rgb(0x17, 0x30, 0x3b),
        panel: Color32::from_rgb(0x18, 0x38, 0x46),
        well: Color32::from_rgb(0x0a, 0x1c, 0x25),
        card_a: Color32::from_rgb(0x1f, 0x45, 0x55),
        card_b: Color32::from_rgb(0x12, 0x2d, 0x39),
    },
];
static PALETTE: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// Picks the set by its key; an unknown key (one of an older PlayVice) is the first set. Gives its place in PALETTES.
pub fn set_palette(key: &str) -> usize {
    let at = PALETTES.iter().position(|s| s.key == key).unwrap_or(0);
    PALETTE.store(at, std::sync::atomic::Ordering::Relaxed);
    at
}

/// The set that is on.
pub fn set() -> &'static Set {
    &PALETTES[PALETTE.load(std::sync::atomic::Ordering::Relaxed)]
}
pub fn accent() -> Color32 {
    set().accent
}
pub fn gold() -> Color32 {
    set().gold
}
pub fn berry() -> Color32 {
    set().berry
}
pub fn ember() -> Color32 {
    set().ember
}

pub const INK: Color32 = Color32::from_rgb(0xfb, 0xf3, 0xe4);
pub const MUTED: Color32 = Color32::from_rgb(0xcf, 0xd3, 0xcb);
/// Quieter than MUTED: a caption under a figure, a path.
pub const FAINT: Color32 = Color32::from_rgb(0xa3, 0xac, 0xa6);
/// The green and red of "good" and "wrong".
pub const SUCCESS: Color32 = Color32::from_rgb(0x74, 0xe0, 0xa0);
pub const ERROR: Color32 = Color32::from_rgb(0xff, 0x8a, 0x80);
/// A switch that is on.
pub const ON: Color32 = Color32::from_rgb(0x2c, 0x9a, 0x63);
/// What stands on berry, ember and pine.
pub const ON_ACCENT: Color32 = Color32::from_rgb(0xff, 0xf8, 0xec);
pub const WARN: Color32 = Color32::from_rgb(0xff, 0xbd, 0x5e);
pub const NVIDIA: Color32 = Color32::from_rgb(0x9c, 0xdc, 0x3c);
pub const AMD: Color32 = Color32::from_rgb(0xff, 0x7a, 0x6e);
/// A hairline between surfaces.
pub const LINE: Color32 = Color32::from_rgba_premultiplied(30, 29, 27, 30);

/// The surfaces, from the window's ground up. The ground itself is drawn (deck::backdrop), so the bars at the top and
/// the bottom let a little of it through.
pub fn base() -> Color32 {
    set().sky[1]
}
pub fn side() -> Color32 {
    with_alpha(mix(set().sky[2], Color32::BLACK, 0.15), 190)
}
pub fn bar() -> Color32 {
    with_alpha(mix(set().sky[2], Color32::BLACK, 0.25), 235)
}
pub fn panel() -> Color32 {
    with_alpha(set().panel, 240)
}
/// What stands over the page: a dialog, the open quick settings.
pub fn sheet() -> Color32 {
    with_alpha(set().panel, 252)
}
/// Over the page, behind a dialog. `came`: how far it has come in.
pub fn veil(came: f32) -> Color32 {
    with_alpha(mix(set().sky[2], Color32::BLACK, 0.6), (195.0 * came) as u8)
}
/// A field or a row of picks, sunk into a panel.
pub fn well() -> Color32 {
    set().well
}

pub fn rgba(r: u8, g: u8, b: u8, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(r, g, b, a)
}

pub fn with_alpha(c: Color32, a: u8) -> Color32 {
    rgba(c.r(), c.g(), c.b(), a)
}

pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let f = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgba_premultiplied(f(a.r(), b.r()), f(a.g(), b.g()), f(a.b(), b.b()), f(a.a(), b.a()))
}

/// A fixed pseudo-random number in [0, 1) for each i: the same brushed metal every time.
pub fn hash(i: u32) -> f32 {
    let mut x = i.wrapping_mul(0x9E37_79B9) ^ 0x85EB_CA6B;
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    x = x.wrapping_mul(0x297A_2D39);
    x ^= x >> 15;
    (x & 0x00FF_FFFF) as f32 / 16_777_216.0
}

/// Buttons, labels and figures.
pub fn display(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("display".into()))
}
/// The large titles.
pub fn script(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("display".into()))
}
/// PlayVice's name.
pub fn brand(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("brand".into()))
}
/// What is written on a cassette by hand.
pub fn hand(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("hand".into()))
}
pub fn body(size: f32) -> FontId {
    FontId::new(size, FontFamily::Proportional)
}
pub fn strong(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("strong".into()))
}

/// The fonts, once at the start.
pub fn setup(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    for (name, bytes) in [
        ("michroma", &include_bytes!("../assets/Michroma-Regular.ttf")[..]),
        ("grace", &include_bytes!("../assets/CoveredByYourGrace.ttf")[..]),
        ("barlow-condensed", &include_bytes!("../assets/BarlowCondensed-SemiBold.ttf")[..]),
        ("barlow", &include_bytes!("../assets/Barlow-Medium.ttf")[..]),
        ("barlow-semibold", &include_bytes!("../assets/Barlow-SemiBold.ttf")[..]),
    ] {
        fonts.font_data.insert(name.into(), Arc::new(egui::FontData::from_static(bytes)));
    }
    // egui's own fonts stay behind ours, for the signs ours lack
    let fallback = fonts.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    let with = |first: &str| std::iter::once(first.to_string()).chain(fallback.iter().cloned()).collect::<Vec<_>>();
    fonts.families.insert(FontFamily::Proportional, with("barlow"));
    fonts.families.insert(FontFamily::Name("display".into()), with("barlow-condensed"));
    fonts.families.insert(FontFamily::Name("brand".into()), with("michroma"));
    fonts.families.insert(FontFamily::Name("hand".into()), with("grace"));
    fonts.families.insert(FontFamily::Name("strong".into()), with("barlow-semibold"));
    ctx.set_fonts(fonts);
    ctx.set_theme(egui::Theme::Dark);
    dress(ctx);
}

/// The colours of egui's own widgets, at the start and when another set is picked.
pub fn dress(ctx: &egui::Context) {
    ctx.all_styles_mut(|s| {
        use egui::TextStyle as T;
        s.text_styles.insert(T::Body, body(14.5));
        s.text_styles.insert(T::Button, display(17.0));
        s.text_styles.insert(T::Small, body(12.0));
        s.text_styles.insert(T::Heading, display(28.0));
        s.spacing.item_spacing = vec2(10.0, 8.0);
        s.spacing.button_padding = vec2(14.0, 6.0);
        s.spacing.interact_size.y = 32.0;
        let v = &mut s.visuals;
        let (still, over) = (mix(set().panel, Color32::WHITE, 0.07), mix(set().panel, Color32::WHITE, 0.15));
        v.panel_fill = Color32::TRANSPARENT;
        v.window_fill = sheet();
        v.extreme_bg_color = well();
        v.faint_bg_color = with_alpha(still, 160);
        v.hyperlink_color = accent();
        v.selection.bg_fill = with_alpha(berry(), 150);
        v.selection.stroke = Stroke::new(1.5, INK);
        let r = CornerRadius::same(10);
        let w = &mut v.widgets;
        w.noninteractive.fg_stroke = Stroke::new(1.0, INK);
        w.noninteractive.bg_stroke = Stroke::new(1.0, rgba(255, 255, 255, 26));
        w.noninteractive.corner_radius = r;
        w.inactive.bg_fill = still;
        w.inactive.weak_bg_fill = still;
        w.inactive.bg_stroke = Stroke::new(1.0, rgba(255, 255, 255, 34));
        w.inactive.fg_stroke = Stroke::new(1.0, INK);
        w.inactive.corner_radius = r;
        w.hovered.bg_fill = over;
        w.hovered.weak_bg_fill = over;
        w.hovered.bg_stroke = Stroke::new(1.0, accent());
        w.hovered.fg_stroke = Stroke::new(1.5, Color32::WHITE);
        w.hovered.corner_radius = r;
        w.active.bg_fill = berry();
        w.active.weak_bg_fill = berry();
        w.active.bg_stroke = Stroke::new(1.0, gold());
        w.active.fg_stroke = Stroke::new(1.5, Color32::WHITE);
        w.active.corner_radius = r;
        w.open = w.hovered;
    });
}

/// A rounded rectangle filled with a colour running from left to right.
fn gradient_rrect(p: &Painter, r: Rect, rad: f32, left: Color32, right: Color32) {
    let rad = rad.min(r.height() * 0.5).min(r.width() * 0.5);
    let corners = [
        (r.right() - rad, r.bottom() - rad, 0.0f32),
        (r.left() + rad, r.bottom() - rad, 90.0),
        (r.left() + rad, r.top() + rad, 180.0),
        (r.right() - rad, r.top() + rad, 270.0),
    ];
    let mut pts = Vec::with_capacity(44);
    for (cx, cy, start) in corners {
        for k in 0..=10 {
            let a = (start + 9.0 * k as f32).to_radians();
            pts.push(pos2(cx + rad * a.cos(), cy + rad * a.sin()));
        }
    }
    let col = |x: f32| mix(left, right, (x - r.left()) / r.width());
    let mut m = Mesh::default();
    m.colored_vertex(r.center(), col(r.center().x));
    for q in &pts {
        m.colored_vertex(*q, col(q.x));
    }
    let n = pts.len() as u32;
    for k in 0..n {
        m.add_triangle(0, 1 + k, 1 + (k + 1) % n);
    }
    p.add(Shape::mesh(m));
}

/// A panel on the window's ground.
pub fn glass() -> egui::Frame {
    egui::Frame::NONE
        .fill(panel())
        .stroke(Stroke::new(1.0, LINE))
        .corner_radius(CornerRadius::same(14))
        .inner_margin(egui::Margin::same(18))
}

/// One line of text, cut with an ellipsis where it would pass `max_width`.
pub fn elided(p: &Painter, text: &str, font: FontId, color: Color32, max_width: f32) -> Arc<egui::Galley> {
    let mut job = LayoutJob::simple_singleline(text.to_string(), font, color);
    job.wrap =
        TextWrapping { max_width: max_width.max(8.0), max_rows: 1, break_anywhere: true, overflow_character: Some('\u{2026}') };
    p.layout_job(job)
}

/// Text of at most `rows` lines within `max_width`, the last cut with an ellipsis.
pub fn wrapped(p: &Painter, text: &str, font: FontId, color: Color32, max_width: f32, rows: usize) -> Arc<egui::Galley> {
    let mut job = LayoutJob::simple(text.to_string(), font, color, max_width.max(8.0));
    job.wrap = TextWrapping {
        max_width: max_width.max(8.0),
        max_rows: rows,
        break_anywhere: false,
        overflow_character: Some('\u{2026}'),
    };
    p.layout_job(job)
}

/// A small label in capitals with air between the letters.
pub fn spaced(p: &Painter, text: &str, size: f32, color: Color32) -> Arc<egui::Galley> {
    let format = TextFormat { font_id: display(size), color, extra_letter_spacing: size * 0.09, ..Default::default() };
    p.layout_job(LayoutJob::single_section(text.to_string(), format))
}

/// Chips from left to right, starting at `left_top`: as many as fit.
pub fn chips(p: &Painter, left_top: Pos2, items: &[(String, Color32)]) {
    let mut x = left_top.x;
    for (t, c) in items {
        let g = p.layout_no_wrap(t.clone(), display(14.5), *c);
        let w = g.size().x + 20.0;
        if x + w > p.clip_rect().right() {
            break;
        }
        let r = Rect::from_min_size(pos2(x, left_top.y), vec2(w, 24.0));
        p.rect_filled(r, CornerRadius::same(12), with_alpha(mix(well(), *c, 0.14), 235));
        p.rect_stroke(r, CornerRadius::same(12), Stroke::new(1.0, c.gamma_multiply(0.8)), StrokeKind::Inside);
        p.galley(r.center() - g.size() * 0.5, g, *c);
        x += w + 7.0;
    }
}

/// A row of choices of which one is on: `chosen` is its place in `options`.
pub fn segmented(ui: &mut egui::Ui, width: f32, options: &[String], chosen: &mut usize) {
    let (rect, _) = ui.allocate_exact_size(vec2(width, 30.0), Sense::hover());
    let p = ui.painter().clone();
    p.rect_filled(rect, CornerRadius::same(15), well());
    p.rect_stroke(rect, CornerRadius::same(15), Stroke::new(1.0, LINE), StrokeKind::Inside);
    let each = rect.width() / options.len().max(1) as f32;
    for (i, text) in options.iter().enumerate() {
        let r = Rect::from_min_size(pos2(rect.left() + each * i as f32, rect.top()), vec2(each, rect.height()));
        let resp = ui.interact(r, ui.scope_id().with(("segment", i)), Sense::click());
        let on = ui.ctx().animate_bool(resp.id.with("on"), *chosen == i);
        if on > 0.0 {
            let inner = r.shrink(3.0);
            gradient_rrect(&p, inner, 12.0, with_alpha(berry(), (255.0 * on) as u8), with_alpha(ember(), (255.0 * on) as u8));
        }
        let colour = if *chosen == i {
            ON_ACCENT
        } else if resp.hovered() {
            INK
        } else {
            MUTED
        };
        let g = p.layout_no_wrap(text.clone(), display(14.5), colour);
        p.galley(r.center() - g.size() * 0.5, g, colour);
        if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
            *chosen = i;
        }
    }
}

/// A small caption over a field.
pub fn caption(ui: &mut egui::Ui, text: &str) {
    ui.label(egui::RichText::new(text).font(display(16.0)).color(MUTED));
}

/// Pills from right to left, ending at `right_top`: as many as fit before `least`.
pub fn pills(p: &Painter, right_top: Pos2, least: f32, items: &[(String, Color32)]) {
    let mut x = right_top.x;
    for (t, c) in items.iter().rev() {
        let g = p.layout_no_wrap(t.clone(), display(14.5), *c);
        let w = g.size().x + 24.0;
        if x - w < least {
            continue;
        }
        let r = Rect::from_min_size(pos2(x - w, right_top.y), vec2(w, 28.0));
        p.rect_filled(r, CornerRadius::same(14), with_alpha(well(), 215));
        p.rect_stroke(r, CornerRadius::same(14), Stroke::new(1.0, c.gamma_multiply(0.75)), StrokeKind::Inside);
        p.galley(r.center() - g.size() * 0.5, g, *c);
        x -= w + 8.0;
    }
}

/// A key of the deck: a block that stands out of the metal, and goes in when it is pressed. `down`: it is in and stays
/// in (what runs, what is chosen), with its lamp on.
#[allow(clippy::too_many_arguments)]
pub fn key(
    ui: &mut egui::Ui,
    rect: Rect,
    salt: &str,
    text: &str,
    icon: Option<Sign>,
    face: Color32,
    down: bool,
    enabled: bool,
) -> egui::Response {
    let resp = ui.interact(rect, ui.scope_id().with(("key", salt)), if enabled { Sense::click() } else { Sense::hover() });
    let hover = ui.ctx().animate_bool_with_time(resp.id.with("hover"), enabled && resp.hovered(), 0.12);
    let held = down || (enabled && resp.is_pointer_button_down_on());
    let press = ui.ctx().animate_bool_with_time(resp.id.with("press"), held, 0.07);
    let p = ui.painter();
    // the slot it stands in, then the block: its foot shows as long as it is out
    p.rect_filled(rect.expand(3.0), CornerRadius::same(9), rgba(0, 0, 0, 150));
    let out = 6.0 * (1.0 - press);
    let face = if enabled || down { face } else { mix(face, set().plate_b, 0.55) };
    let foot = mix(face, Color32::BLACK, 0.45);
    p.rect_filled(Rect::from_min_max(rect.min + vec2(0.0, 4.0), rect.max), CornerRadius::same(7), foot);
    let top = Rect::from_min_max(rect.min + vec2(0.0, 6.0 - out), rect.max - vec2(0.0, out));
    fx::fill(p, top, 7.0, mix(face, Color32::WHITE, 0.14 + 0.10 * hover), mix(face, Color32::BLACK, 0.10 + 0.10 * press));
    p.hline(top.x_range().shrink(6.0), top.top() + 1.0, Stroke::new(1.0, rgba(255, 255, 255, 90)));
    let light = (face.r() as u32 * 3 + face.g() as u32 * 6 + face.b() as u32) / 10 > 140;
    let ink = if light { Color32::from_rgb(0x24, 0x1f, 0x1c) } else { ON_ACCENT };
    let ink = if enabled || down { ink } else { with_alpha(ink, 120) };
    let big = (top.height() * 0.46).clamp(15.0, 27.0);
    let g = p.layout_no_wrap(text.to_string(), display(big), ink);
    let iw = if icon.is_some() { big * 0.72 } else { 0.0 };
    let air = if icon.is_some() && !text.is_empty() { 11.0 } else { 0.0 };
    let x0 = top.center().x - (iw + air + g.size().x) * 0.5;
    if let Some(s) = icon {
        sign(p, s, pos2(x0 + iw * 0.5, top.center().y), iw, ink);
    }
    p.galley(pos2(x0 + iw + air, top.center().y - g.size().y * 0.5), g, ink);
    if down {
        let lamp = pos2(top.right() - 10.0, top.top() + 10.0);
        fx::light(p, lamp, 13.0, with_alpha(gold(), 150));
        p.circle_filled(lamp, 3.0, mix(gold(), Color32::WHITE, 0.4));
    }
    if enabled {
        fx::ripple(ui, &resp, top, 7.0, Color32::WHITE);
    }
    resp.on_hover_cursor(if enabled { egui::CursorIcon::PointingHand } else { egui::CursorIcon::Default })
}

/// The window's icon: a cassette with a Play sign (icon.rs).
pub fn icon(size: u32) -> egui::IconData {
    egui::IconData { rgba: crate::icon::pixels(size), width: size, height: size }
}

/// The icon as a PNG file (for a desktop shortcut).
pub fn icon_png(size: u32) -> Vec<u8> {
    crate::icon::png(size)
}

// ---------------------------------------------------------------- the parts of the three pages

/// A colour running from left to right over a rectangle.
pub fn hgrad(p: &Painter, r: Rect, left: Color32, right: Color32) {
    let mut m = Mesh::default();
    m.colored_vertex(r.left_top(), left);
    m.colored_vertex(r.right_top(), right);
    m.colored_vertex(r.right_bottom(), right);
    m.colored_vertex(r.left_bottom(), left);
    m.add_triangle(0, 1, 2);
    m.add_triangle(0, 2, 3);
    p.add(Shape::mesh(m));
}

/// A card with a lit edge over a deep ground: the edge is brightest where the pointer is near, `lit` (0 to 1)
/// brightens all of it (a card under the pointer), and with `beam` it is lit all round (the chosen card).
pub fn glow_card(ui: &egui::Ui, r: Rect, rad: f32, lit: f32, beam: bool) {
    let p = ui.painter();
    let f = fx::get(ui.ctx());
    fx::fill(p, r, rad, set().card_a, set().card_b);
    if let Some(at) = f.pointer.filter(|at| r.contains(*at)) {
        fx::light(&p.with_clip_rect(r.shrink(2.0)), at, 250.0, with_alpha(gold(), 16));
    }
    fx::lit_edge(p, r, rad, f, lit, beam);
}

/// The small drawn signs.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sign {
    Play,
    Grid,
    Sliders,
    Folder,
    Cube,
    Gauge,
    List,
    Check,
    Cross,
    Warn,
    Plus,
    Screen,
    Chip,
    Memory,
    Disk,
    Stop,
}

/// A sign of `size` points about `c`.
pub fn sign(p: &Painter, s: Sign, c: Pos2, size: f32, col: Color32) {
    let u = size * 0.5;
    let st = Stroke::new((size * 0.10).max(1.4), col);
    let at = |x: f32, y: f32| c + vec2(x, y) * u;
    let line = |a: (f32, f32), b: (f32, f32)| {
        p.line_segment([at(a.0, a.1), at(b.0, b.1)], st);
    };
    let frame = |x0: f32, y0: f32, x1: f32, y1: f32| {
        p.rect_stroke(
            Rect::from_min_max(at(x0, y0), at(x1, y1)),
            CornerRadius::same((size * 0.12) as u8),
            st,
            StrokeKind::Middle,
        );
    };
    match s {
        Sign::Stop => {
            p.rect_filled(Rect::from_center_size(c, Vec2::splat(size * 0.86)), CornerRadius::same(2), col);
        }
        Sign::Play => {
            p.add(Shape::convex_polygon(vec![at(-0.55, -0.85), at(0.85, 0.0), at(-0.55, 0.85)], col, Stroke::NONE));
        }
        Sign::Grid => {
            for (x, y) in [(-0.5f32, -0.5f32), (0.5, -0.5), (-0.5, 0.5), (0.5, 0.5)] {
                p.rect_filled(Rect::from_center_size(at(x, y), vec2(u * 0.74, u * 0.74)), CornerRadius::same(2), col);
            }
        }
        Sign::Sliders => {
            for (y, knob) in [(-0.65f32, 0.35f32), (0.0, -0.4), (0.65, 0.1)] {
                line((-0.9, y), (0.9, y));
                p.circle_filled(at(knob, y), size * 0.15, col);
            }
        }
        Sign::Folder => {
            p.add(Shape::closed_line(
                vec![at(-0.9, -0.62), at(-0.25, -0.62), at(0.02, -0.34), at(0.9, -0.34), at(0.9, 0.66), at(-0.9, 0.66)],
                st,
            ));
        }
        Sign::Cube => {
            p.add(Shape::closed_line(
                vec![at(0.0, -0.92), at(0.8, -0.46), at(0.8, 0.46), at(0.0, 0.92), at(-0.8, 0.46), at(-0.8, -0.46)],
                st,
            ));
            line((0.0, 0.0), (0.0, 0.92));
            line((0.0, 0.0), (0.8, -0.46));
            line((0.0, 0.0), (-0.8, -0.46));
        }
        Sign::Gauge => {
            let arc: Vec<Pos2> = (0..=14)
                .map(|k| (195.0 + 150.0 * k as f32 / 14.0).to_radians())
                .map(|a: f32| at(0.9 * a.cos(), 0.35 + 0.9 * a.sin()))
                .collect();
            p.add(Shape::line(arc, st));
            line((0.0, 0.35), (0.42, -0.28));
            p.circle_filled(at(0.0, 0.35), size * 0.09, col);
        }
        Sign::List => {
            for y in [-0.62f32, 0.0, 0.62] {
                p.circle_filled(at(-0.72, y), size * 0.09, col);
                line((-0.3, y), (0.9, y));
            }
        }
        Sign::Check => {
            p.add(Shape::line(vec![at(-0.7, 0.05), at(-0.2, 0.55), at(0.75, -0.5)], st));
        }
        Sign::Cross => {
            line((-0.55, -0.55), (0.55, 0.55));
            line((-0.55, 0.55), (0.55, -0.55));
        }
        Sign::Warn => {
            line((0.0, -0.65), (0.0, 0.15));
            p.circle_filled(at(0.0, 0.6), size * 0.08, col);
        }
        Sign::Plus => {
            line((-0.7, 0.0), (0.7, 0.0));
            line((0.0, -0.7), (0.0, 0.7));
        }
        Sign::Screen => {
            frame(-0.9, -0.72, 0.9, 0.36);
            line((0.0, 0.36), (0.0, 0.76));
            line((-0.42, 0.78), (0.42, 0.78));
        }
        Sign::Chip => {
            frame(-0.55, -0.55, 0.55, 0.55);
            for k in [-0.3f32, 0.0, 0.3] {
                line((k, -0.55), (k, -0.9));
                line((k, 0.55), (k, 0.9));
                line((-0.55, k), (-0.9, k));
                line((0.55, k), (0.9, k));
            }
        }
        Sign::Memory => {
            frame(-0.9, -0.45, 0.9, 0.3);
            for k in [-0.6f32, -0.2, 0.2, 0.6] {
                line((k, 0.3), (k, 0.7));
            }
        }
        Sign::Disk => {
            frame(-0.85, -0.6, 0.85, 0.6);
            line((-0.5, 0.2), (0.1, 0.2));
            p.circle_filled(at(0.5, 0.2), size * 0.08, col);
        }
    }
}

/// The three pages.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Nav {
    Play,
    Library,
    Settings,
}

/// The three pages as words in the bar at the top, a lamp under the one that is open: it slides to another. Gives the
/// page that was clicked.
pub fn tabs(ui: &mut egui::Ui, rect: Rect, chosen: Nav) -> Option<Nav> {
    let items =
        [(Nav::Play, Sign::Play, "PLAY"), (Nav::Library, Sign::Grid, "LIBRARY"), (Nav::Settings, Sign::Sliders, "SETTINGS")];
    let each = rect.width() / items.len() as f32;
    let p = ui.painter().clone();
    let at = items.iter().position(|(n, _, _)| *n == chosen).unwrap_or(0) as f32;
    let x = ui.ctx().animate_value_with_time(ui.scope_id().with("tab-lamp"), at, 0.18);
    let lamp = Rect::from_min_size(pos2(rect.left() + each * x + 16.0, rect.bottom() - 3.0), vec2(each - 32.0, 3.0));
    fx::light(&p.with_clip_rect(rect), lamp.center(), each * 0.5, with_alpha(berry(), 70));
    p.rect_filled(lamp, CornerRadius::same(2), berry());
    let mut clicked = None;
    for (i, (nav, s, label)) in items.iter().enumerate() {
        let r = Rect::from_min_size(pos2(rect.left() + each * i as f32, rect.top()), vec2(each, rect.height()));
        let resp = ui.interact(r, ui.scope_id().with(("tab", i)), Sense::click());
        let hover = ui.ctx().animate_bool_with_time(resp.id.with("hover"), resp.hovered(), 0.14);
        let on = *nav == chosen;
        let col = if on { Color32::WHITE } else { mix(MUTED, Color32::WHITE, hover) };
        let g = p.layout_no_wrap(label.to_string(), display(18.0), col);
        let x0 = r.center().x - (g.size().x + 22.0) * 0.5;
        sign(&p, *s, pos2(x0 + 6.0, r.center().y), 13.0, if on { mix(berry(), Color32::WHITE, 0.35) } else { col });
        p.galley(pos2(x0 + 22.0, r.center().y - g.size().y * 0.5), g, col);
        if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() && !on {
            clicked = Some(*nav);
        }
    }
    clicked
}

/// A page's heading: a small line over a large one.
pub fn heading(ui: &mut egui::Ui, small: &str, big: &str) {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 70.0), Sense::hover());
    let p = ui.painter();
    p.galley(pos2(r.left(), r.top() + 2.0), spaced(p, small, 12.5, accent()), accent());
    p.text(pos2(r.left(), r.top() + 16.0), Align2::LEFT_TOP, big, script(44.0), INK);
}

/// A list of sections in a box (the settings page's left side): the light behind the chosen one slides to it.
/// Gives the place of the one that was clicked.
pub fn nav_list(ui: &mut egui::Ui, width: f32, items: &[&str], chosen: usize) -> Option<usize> {
    let (row, gap, pad) = (38.0, 4.0, 8.0);
    let (rect, _) = ui.allocate_exact_size(vec2(width, items.len() as f32 * (row + gap) - gap + pad * 2.0), Sense::hover());
    let p = ui.painter().clone();
    let f = fx::get(ui.ctx());
    p.rect_filled(rect, CornerRadius::same(16), panel());
    fx::lit_edge(&p, rect, 16.0, f, 0.12, false);
    let slot =
        |i: f32| Rect::from_min_size(pos2(rect.left() + pad, rect.top() + pad + i * (row + gap)), vec2(width - pad * 2.0, row));
    let slid = ui.ctx().animate_value_with_time(ui.scope_id().with("nav-light"), chosen as f32, 0.2);
    let mark = slot(slid);
    gradient_rrect(&p, mark, 10.0, berry(), ember());
    p.rect_stroke(mark, CornerRadius::same(10), Stroke::new(1.0, with_alpha(INK, 60)), StrokeKind::Inside);
    let mut clicked = None;
    for (i, text) in items.iter().enumerate() {
        let r = slot(i as f32);
        let resp = ui.interact(r, ui.scope_id().with(("nav", i)), Sense::click());
        let hover = ui.ctx().animate_bool_with_time(resp.id.with("hover"), resp.hovered(), 0.12);
        if i != chosen && hover > 0.0 {
            p.rect_filled(r, CornerRadius::same(10), rgba(255, 255, 255, (13.0 * hover) as u8));
        }
        let col = if i == chosen { Color32::WHITE } else { mix(MUTED, INK, hover) };
        p.text(pos2(r.left() + 14.0 + 3.0 * hover, r.center().y), Align2::LEFT_CENTER, text, strong(14.5), col);
        fx::ripple(ui, &resp, r, 10.0, Color32::WHITE);
        if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() && i != chosen {
            clicked = Some(i);
        }
    }
    clicked
}

/// What a button is for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    /// The thing to do here.
    Primary,
    Plain,
    /// Something that deletes.
    Danger,
}

/// A button: it lifts a little under the pointer, gives under a press, and a click leaves a ring on it.
pub fn btn(ui: &mut egui::Ui, text: &str, size: Vec2, kind: Kind, enabled: bool) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(size, if enabled { Sense::click() } else { Sense::hover() });
    let f = fx::get(ui.ctx());
    let hover = ui.ctx().animate_bool_with_time(resp.id.with("hover"), enabled && resp.hovered(), 0.12);
    let press = ui.ctx().animate_bool_with_time(resp.id.with("press"), enabled && resp.is_pointer_button_down_on(), 0.07);
    let r = fx::scaled(rect, 1.0 + 0.025 * hover - 0.05 * press).translate(vec2(0.0, -1.5 * hover * (1.0 - press)));
    let p = ui.painter();
    let rad = 10.0;
    let fg = match kind {
        _ if !enabled => {
            p.rect_filled(r, CornerRadius::same(10), rgba(255, 255, 255, 8));
            p.rect_stroke(r, CornerRadius::same(10), Stroke::new(1.0, rgba(255, 255, 255, 18)), StrokeKind::Inside);
            with_alpha(FAINT, 170)
        }
        Kind::Primary => {
            if hover > 0.0 {
                p.rect_stroke(
                    r.expand(3.0),
                    CornerRadius::same(13),
                    Stroke::new(3.0, with_alpha(berry(), (46.0 * hover) as u8)),
                    StrokeKind::Outside,
                );
            }
            gradient_rrect(p, r, rad, berry(), ember());
            if hover > 0.0 && f.moving {
                fx::sweep(p, r, (f.t * 0.85).fract() as f32, 58);
                ui.ctx().request_repaint();
            }
            ON_ACCENT
        }
        Kind::Plain => {
            p.rect_filled(r, CornerRadius::same(10), rgba(255, 255, 255, (13.0 + 14.0 * hover) as u8));
            p.rect_stroke(
                r,
                CornerRadius::same(10),
                Stroke::new(1.0, mix(rgba(255, 255, 255, 40), accent(), hover)),
                StrokeKind::Inside,
            );
            mix(INK, Color32::WHITE, hover)
        }
        Kind::Danger => {
            p.rect_filled(r, CornerRadius::same(10), with_alpha(ERROR, (96.0 + 60.0 * hover) as u8));
            p.rect_stroke(r, CornerRadius::same(10), Stroke::new(1.0, with_alpha(ERROR, 220)), StrokeKind::Inside);
            Color32::WHITE
        }
    };
    let g = elided(p, text, display(16.5), fg, r.width() - 14.0);
    p.galley(r.center() - g.size() * 0.5, g, fg);
    if enabled {
        fx::ripple(ui, &resp, r, rad, Color32::WHITE);
    }
    resp.on_hover_cursor(if enabled { egui::CursorIcon::PointingHand } else { egui::CursorIcon::Default })
}

/// A switch; true when it was clicked.
pub fn toggle(ui: &mut egui::Ui, on: bool, enabled: bool) -> bool {
    let (rect, resp) = ui.allocate_exact_size(vec2(50.0, 28.0), if enabled { Sense::click() } else { Sense::hover() });
    let k = ui.ctx().animate_bool_with_time(resp.id.with("on"), on, 0.16);
    let hover = ui.ctx().animate_bool_with_time(resp.id.with("hover"), enabled && resp.hovered(), 0.12);
    let p = ui.painter();
    let dim = if enabled { 1.0 } else { 0.45 };
    p.rect_filled(rect, CornerRadius::same(14), well());
    if k > 0.0 {
        gradient_rrect(
            p,
            rect,
            14.0,
            with_alpha(ON, (255.0 * k * dim) as u8),
            with_alpha(mix(ON, Color32::BLACK, 0.2), (255.0 * k * dim) as u8),
        );
    }
    p.rect_stroke(
        rect,
        CornerRadius::same(14),
        Stroke::new(1.0, mix(rgba(255, 255, 255, 46), accent(), k.max(hover) * 0.6 * dim)),
        StrokeKind::Inside,
    );
    let c = pos2(rect.left() + 14.0 + (rect.width() - 28.0) * k, rect.center().y);
    let ball = if enabled { Color32::from_rgb(0xf2, 0xec, 0xdf) } else { FAINT };
    p.circle_filled(c + vec2(0.0, 1.0), 10.0 + hover, rgba(0, 0, 0, 90));
    p.circle_filled(c, 9.6 + hover, ball);
    for k in [-3.0, 0.0, 3.0] {
        p.vline(c.x + k, c.y - 3.5..=c.y + 3.5, Stroke::new(1.0, rgba(0, 0, 0, 60)));
    }
    enabled && resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
}

/// How wide a row of picks with these texts is.
pub fn picks_width<T: AsRef<str>>(ui: &egui::Ui, options: &[T]) -> f32 {
    options.iter().map(|t| ui.painter().layout_no_wrap(t.as_ref().to_string(), strong(13.0), INK).size().x + 22.0).sum::<f32>()
        + 6.0
}

/// A row of picks as wide as their texts: `chosen` is the place of the one that is on (none for a value the row
/// lacks), and the light behind it slides to another. Gives the place of another one when it was clicked.
pub fn picks(ui: &mut egui::Ui, salt: &str, options: &[&str], chosen: Option<usize>, enabled: bool) -> Option<usize> {
    let font = strong(13.0);
    let widths: Vec<f32> =
        options.iter().map(|t| ui.painter().layout_no_wrap(t.to_string(), font.clone(), INK).size().x + 22.0).collect();
    let total = widths.iter().sum::<f32>() + 6.0;
    let (rect, _) = ui.allocate_exact_size(vec2(total, 30.0), Sense::hover());
    let p = ui.painter().clone();
    p.rect_filled(rect, CornerRadius::same(9), well());
    p.rect_stroke(rect, CornerRadius::same(9), Stroke::new(1.0, LINE), StrokeKind::Inside);
    let lefts: Vec<f32> = widths
        .iter()
        .scan(3.0, |x, w| {
            let at = *x;
            *x += w;
            Some(at)
        })
        .collect();
    let dim = if enabled { 1.0 } else { 0.45 };
    let id = ui.scope_id().with((salt, "light"));
    if let Some(i) = chosen.filter(|i| *i < options.len()) {
        // where the light is, from the row's left: it runs to the chosen pick
        let x = ui.ctx().animate_value_with_time(id.with("x"), lefts[i], 0.15);
        let w = ui.ctx().animate_value_with_time(id.with("w"), widths[i], 0.15);
        let r = Rect::from_min_size(pos2(rect.left() + x, rect.top() + 3.0), vec2(w, rect.height() - 6.0));
        gradient_rrect(&p, r, 7.0, with_alpha(berry(), (255.0 * dim) as u8), with_alpha(ember(), (255.0 * dim) as u8));
    }
    let mut picked = None;
    for (i, text) in options.iter().enumerate() {
        let r = Rect::from_min_size(pos2(rect.left() + lefts[i], rect.top() + 3.0), vec2(widths[i], rect.height() - 6.0));
        let resp = ui.interact(r, ui.scope_id().with((salt, i)), if enabled { Sense::click() } else { Sense::hover() });
        let hover = ui.ctx().animate_bool_with_time(resp.id.with("hover"), enabled && resp.hovered(), 0.1);
        if chosen != Some(i) && hover > 0.0 {
            p.rect_filled(r, CornerRadius::same(7), rgba(255, 255, 255, (20.0 * hover) as u8));
        }
        let colour = if chosen == Some(i) {
            ON_ACCENT
        } else if !enabled {
            FAINT
        } else {
            mix(MUTED, Color32::WHITE, hover)
        };
        let g = p.layout_no_wrap(text.to_string(), font.clone(), colour);
        p.galley(r.center() - g.size() * 0.5, g, colour);
        if enabled {
            fx::ripple(ui, &resp, r, 7.0, Color32::WHITE);
        }
        if enabled && resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() && chosen != Some(i) {
            picked = Some(i);
        }
    }
    picked
}

/// A settings row: the option's name and what it does on the left, its control on the right, a hairline under it.
pub fn setting_row<R>(ui: &mut egui::Ui, title: &str, about: &str, control: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let w = ui.available_width();
    let out = ui
        .horizontal(|ui| {
            ui.set_width(w);
            let left = (w * 0.5).max(240.0).min(w - 200.0).max(160.0);
            ui.allocate_ui_with_layout(vec2(left, 0.0), egui::Layout::top_down(egui::Align::LEFT), |ui| {
                ui.set_width(left);
                ui.spacing_mut().item_spacing.y = 2.0;
                ui.label(egui::RichText::new(title).font(strong(15.0)).color(INK));
                if !about.is_empty() {
                    ui.add(egui::Label::new(egui::RichText::new(about).font(body(12.5)).color(MUTED)).wrap());
                }
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), control).inner
        })
        .inner;
    let (line, _) = ui.allocate_exact_size(vec2(w, 5.0), Sense::hover());
    ui.painter().hline(line.x_range(), line.center().y, Stroke::new(1.0, rgba(255, 255, 255, 13)));
    out
}

/// One of the tiles under the deck: a sign, a value, what it is, and a quieter line; a click goes
/// to where it is set. It lifts under the pointer.
pub fn stat(
    ui: &mut egui::Ui,
    rect: Rect,
    salt: &str,
    s: Sign,
    value: &str,
    label: &str,
    sub: &str,
    tone: Color32,
) -> egui::Response {
    let resp = ui.interact(rect, ui.scope_id().with(("stat", salt)), Sense::click());
    let hover = ui.ctx().animate_bool_with_time(resp.id.with("hover"), resp.hovered(), 0.14);
    let r = rect.translate(vec2(0.0, -3.0 * hover));
    glow_card(ui, r, 14.0, 0.15 + 0.6 * hover, false);
    let p = ui.painter();
    let disc = pos2(r.left() + 30.0, r.top() + 30.0);
    p.circle_filled(disc, 17.0, with_alpha(tone, (26.0 + 22.0 * hover) as u8));
    p.circle_stroke(disc, 17.0, Stroke::new(1.0, with_alpha(tone, 90)));
    sign(p, s, disc, 15.0, tone);
    let (left, w) = (r.left() + 58.0, r.width() - 86.0);
    p.galley(pos2(left, r.top() + 13.0), elided(p, value, strong(20.0), tone, w), tone);
    p.galley(pos2(left, r.top() + 41.0), elided(p, label, body(13.0), INK, w), INK);
    p.galley(pos2(r.left() + 16.0, r.top() + 64.0), elided(p, sub, body(12.0), FAINT, r.width() - 32.0), FAINT);
    // an arrow up and to the right
    let a = pos2(r.right() - 16.0 + 2.0 * hover, r.top() + 20.0 - 2.0 * hover);
    let col = mix(rgba(255, 255, 255, 60), accent(), hover);
    p.line_segment([a + vec2(-7.0, 7.0), a], Stroke::new(1.6, col));
    p.line_segment([a + vec2(-6.0, 0.0), a], Stroke::new(1.6, col));
    p.line_segment([a + vec2(0.0, 6.0), a], Stroke::new(1.6, col));
    fx::ripple(ui, &resp, r, 14.0, Color32::WHITE);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// What the deck's PLAY key stands for now.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CardMode {
    /// A click starts the game.
    Play,
    /// Something is being made ready or started.
    Busy,
    /// Something stands in the way (no game folder, not in the package).
    Blocked,
}

/// A small tag with a light in front that beats (the state of the deck).
pub fn tag(p: &Painter, left_top: Pos2, text: &str, col: Color32, f: fx::Frame) -> Rect {
    let g = p.layout_no_wrap(text.to_string(), display(12.5), Color32::WHITE);
    let r = Rect::from_min_size(left_top, vec2(g.size().x + 30.0, 22.0));
    p.rect_filled(r, CornerRadius::same(6), with_alpha(well(), 200));
    let c = pos2(r.left() + 12.0, r.center().y);
    let beat = if f.moving { fx::pulse(f.t, 1.6) } else { 0.0 };
    p.circle_filled(c, 3.0 + 3.5 * beat, with_alpha(col, (90.0 * (1.0 - beat)) as u8));
    p.circle_filled(c, 3.0, col);
    p.galley(pos2(r.left() + 21.0, r.center().y - g.size().y * 0.5 + 1.0), g, Color32::WHITE);
    r
}

/// Good, a thing to know, or in the way.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tone {
    Good,
    Warn,
    Bad,
}

impl Tone {
    pub fn colour(self) -> Color32 {
        match self {
            Tone::Good => SUCCESS,
            Tone::Warn => WARN,
            Tone::Bad => ERROR,
        }
    }
}

/// A line of a check: a mark in a ring, what was looked at, and what was found.
pub fn check_row(ui: &mut egui::Ui, tone: Tone, name: &str, detail: &str) {
    let w = ui.available_width();
    let g = wrapped(ui.painter(), detail, body(12.5), MUTED, w - 52.0, 4);
    let (r, _) = ui.allocate_exact_size(vec2(w, (30.0 + g.size().y).max(46.0)), Sense::hover());
    let p = ui.painter();
    let c = pos2(r.left() + 18.0, r.top() + 22.0);
    let col = tone.colour();
    p.circle_filled(c, 11.0, with_alpha(col, 30));
    p.circle_stroke(c, 11.0, Stroke::new(1.5, col));
    sign(
        p,
        match tone {
            Tone::Good => Sign::Check,
            Tone::Warn => Sign::Warn,
            Tone::Bad => Sign::Cross,
        },
        c,
        10.0,
        col,
    );
    p.text(pos2(r.left() + 42.0, r.top() + 6.0), Align2::LEFT_TOP, name, strong(14.5), INK);
    p.galley(pos2(r.left() + 42.0, r.top() + 25.0), g, MUTED);
    p.hline(r.x_range(), r.bottom() - 0.5, Stroke::new(1.0, rgba(255, 255, 255, 13)));
}

/// A part of this PC as a small card: a sign, what was found, and what it is.
pub fn spec(ui: &egui::Ui, r: Rect, s: Sign, label: &str, value: &str, sub: &str) {
    glow_card(ui, r, 14.0, 0.12, false);
    let p = ui.painter();
    sign(p, s, pos2(r.left() + 26.0, r.top() + 27.0), 17.0, accent());
    let w = r.width() - 62.0;
    p.galley(pos2(r.left() + 50.0, r.top() + 13.0), elided(p, value, strong(16.0), Color32::WHITE, w), Color32::WHITE);
    let line = if sub.is_empty() { label.to_string() } else { format!("{label} / {sub}") };
    p.galley(pos2(r.left() + 50.0, r.top() + 37.0), elided(p, &line, body(12.0), FAINT, w), FAINT);
}

/// A scale of frame rates from 0 to `top`: the band between `low` and `high`, a mark at `median`, and a smaller
/// one at `slow` (the slowest frame in a hundred).
pub fn meter(ui: &mut egui::Ui, top: f32, low: f32, high: f32, median: f32, slow: Option<f32>) {
    let w = ui.available_width();
    let (r, _) = ui.allocate_exact_size(vec2(w, 44.0), Sense::hover());
    let p = ui.painter();
    let track = Rect::from_min_size(pos2(r.left(), r.top() + 10.0), vec2(w, 8.0));
    let x = |v: f32| track.left() + track.width() * (v / top.max(1.0)).clamp(0.0, 1.0);
    p.rect_filled(track, CornerRadius::same(4), well());
    hgrad(&p.with_clip_rect(track), track, with_alpha(ERROR, 46), with_alpha(SUCCESS, 46));
    let band = Rect::from_min_max(pos2(x(low), track.top()), pos2(x(high).max(x(low) + 4.0), track.bottom()));
    gradient_rrect(p, band, 4.0, ON, SUCCESS);
    if let Some(s) = slow {
        let c = pos2(x(s), track.top() - 2.0);
        p.add(Shape::convex_polygon(vec![c + vec2(-4.0, -6.0), c + vec2(4.0, -6.0), c], accent(), Stroke::NONE));
    }
    let mark = Rect::from_center_size(pos2(x(median), track.center().y), vec2(4.0, 18.0));
    p.rect_filled(mark.expand(2.0), CornerRadius::same(4), with_alpha(gold(), 70));
    p.rect_filled(mark, CornerRadius::same(2), Color32::WHITE);
    let step = if top > 150.0 {
        60.0
    } else if top > 70.0 {
        30.0
    } else {
        15.0
    };
    let mut v = 0.0;
    while v <= top + 0.5 {
        let align = if v == 0.0 {
            Align2::LEFT_TOP
        } else if v + step > top + 0.5 && (top - v).abs() < 0.5 {
            Align2::RIGHT_TOP
        } else {
            Align2::CENTER_TOP
        };
        p.text(pos2(x(v), track.bottom() + 7.0), align, format!("{v:.0}"), body(11.5), FAINT);
        v += step;
    }
}
