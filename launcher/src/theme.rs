//! The look: a dusk-purple window with PlayVice's own picture in it, a sunset over the sea (a striped sun, palms and
//! a city on the shore) that lives: its sun is the Play button. Neon on the dark: the cyan of a sign for what can be
//! clicked, the sun's gold, pink and violet for what is on. What the window has is what Leila's launcher has
//! (github.com/tshadofr/Leila, GPL-3.0-or-later: a rail of three pages, cards with a lit edge, quick settings,
//! rows of picks); how it looks and moves is PlayVice's own (fx.rs).
//! All drawn here (no pictures, nothing of the game's own art); the fonts are three open ones in assets/ (SIL Open
//! Font License: Bebas Neue, Pacifico, Barlow).

use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontFamily, FontId, Painter, Pos2, Rect, Sense, Shape, Stroke, StrokeKind, Vec2,
    epaint::Mesh, pos2, vec2,
};
use eframe::egui::text::{LayoutJob, TextFormat, TextWrapping};
use std::sync::Arc;

use crate::fx;

/// The four colours that carry the look, as a set the player picks (Settings, About, LOOK; colours= of
/// data/play.cfg): its key, its name, and the accent, the gold, the pink and the violet of the first set.
pub const PALETTES: [(&str, &str, [Color32; 4]); 4] = [
    (
        "vice",
        "VICE",
        [
            Color32::from_rgb(0x62, 0xe6, 0xff),
            Color32::from_rgb(0xff, 0xe0, 0x8a),
            Color32::from_rgb(0xff, 0x4f, 0xa0),
            Color32::from_rgb(0x9a, 0x72, 0xff),
        ],
    ),
    (
        "sunset",
        "SUNSET",
        [
            Color32::from_rgb(0xff, 0xb0, 0x6a),
            Color32::from_rgb(0xff, 0xe0, 0x8a),
            Color32::from_rgb(0xff, 0x6a, 0x5d),
            Color32::from_rgb(0xd0, 0x6a, 0xc8),
        ],
    ),
    (
        "ocean",
        "OCEAN",
        [
            Color32::from_rgb(0x5a, 0xe8, 0xc8),
            Color32::from_rgb(0xc8, 0xf2, 0xff),
            Color32::from_rgb(0x4f, 0xa8, 0xff),
            Color32::from_rgb(0x6a, 0x82, 0xff),
        ],
    ),
    (
        "mono",
        "MONO",
        [
            Color32::from_rgb(0xe8, 0xe4, 0xf4),
            Color32::from_rgb(0xff, 0xff, 0xff),
            Color32::from_rgb(0xbd, 0xb4, 0xdc),
            Color32::from_rgb(0x85, 0x7c, 0xa8),
        ],
    ),
];
static PALETTE: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// Picks the set by its key; an unknown key is the first set. Gives its place in PALETTES.
pub fn set_palette(key: &str) -> usize {
    let at = PALETTES.iter().position(|(k, _, _)| *k == key).unwrap_or(0);
    PALETTE.store(at, std::sync::atomic::Ordering::Relaxed);
    at
}

fn colour(n: usize) -> Color32 {
    PALETTES[PALETTE.load(std::sync::atomic::Ordering::Relaxed)].2[n]
}
pub fn accent() -> Color32 {
    colour(0)
}
pub fn gold() -> Color32 {
    colour(1)
}
pub fn pink() -> Color32 {
    colour(2)
}
pub fn violet() -> Color32 {
    colour(3)
}

pub const INK: Color32 = Color32::from_rgb(0xf6, 0xf2, 0xff);
pub const MUTED: Color32 = Color32::from_rgb(0xbd, 0xb4, 0xdc);
/// Quieter than MUTED: a caption under a figure, a path.
pub const FAINT: Color32 = Color32::from_rgb(0x85, 0x7c, 0xa8);
/// The interface's accent (the cyan of a neon sign): what can be clicked, what a figure is.
/// The sun's colours, from its top to the sea: what is on runs from pink into orange, with gold where it is
/// brightest, and violet is the dusk behind it.
pub const ORANGE: Color32 = Color32::from_rgb(0xff, 0x9d, 0x4f);
/// The green and red of "good" and "wrong".
pub const SUCCESS: Color32 = Color32::from_rgb(0x4a, 0xe8, 0x9a);
pub const ERROR: Color32 = Color32::from_rgb(0xff, 0x5d, 0x73);
/// What stands on pink, orange and gold.
pub const ON_ACCENT: Color32 = Color32::from_rgb(0x21, 0x06, 0x2a);
pub const WARN: Color32 = Color32::from_rgb(0xff, 0xb8, 0x4a);
pub const NVIDIA: Color32 = Color32::from_rgb(0x8c, 0xd6, 0x1e);
pub const AMD: Color32 = Color32::from_rgb(0xff, 0x55, 0x55);
/// The surfaces, from the window's ground up: the rail's side, a panel on the ground, the bar at the bottom. The
/// ground itself is drawn (fx::backdrop), so the side and the bar let a little of it through.
pub const BASE: Color32 = Color32::from_rgb(0x0f, 0x09, 0x26);
pub const SIDE: Color32 = Color32::from_rgba_premultiplied(9, 5, 24, 214);
pub const PANEL: Color32 = Color32::from_rgba_premultiplied(24, 15, 52, 238);
pub const BAR: Color32 = Color32::from_rgba_premultiplied(8, 4, 20, 232);
/// A field or a row of picks, sunk into a panel.
pub const WELL: Color32 = Color32::from_rgb(0x0a, 0x06, 0x1b);
/// A hairline between surfaces.
pub const LINE: Color32 = Color32::from_rgba_premultiplied(26, 22, 34, 30);
/// A card's ground, from its top left to its bottom right.
pub const CARD_A: Color32 = Color32::from_rgba_premultiplied(31, 19, 68, 246);
pub const CARD_B: Color32 = Color32::from_rgba_premultiplied(11, 7, 26, 250);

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

/// A fixed pseudo-random number in [0, 1) for each i: the same city and stars every time.
pub fn hash(i: u32) -> f32 {
    let mut x = i.wrapping_mul(0x9E37_79B9) ^ 0x85EB_CA6B;
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    x = x.wrapping_mul(0x297A_2D39);
    x ^= x >> 15;
    (x & 0x00FF_FFFF) as f32 / 16_777_216.0
}

pub fn display(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("display".into()))
}
pub fn body(size: f32) -> FontId {
    FontId::new(size, FontFamily::Proportional)
}
pub fn strong(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("strong".into()))
}

/// Fonts and widget colours, once at the start.
pub fn setup(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    for (name, bytes) in [
        ("bebas", &include_bytes!("../assets/BebasNeue-Regular.ttf")[..]),
        ("pacifico", &include_bytes!("../assets/Pacifico-Regular.ttf")[..]),
        ("barlow", &include_bytes!("../assets/Barlow-Medium.ttf")[..]),
        ("barlow-semibold", &include_bytes!("../assets/Barlow-SemiBold.ttf")[..]),
    ] {
        fonts.font_data.insert(name.into(), Arc::new(egui::FontData::from_static(bytes)));
    }
    // egui's own fonts stay behind ours, for the signs ours lack
    let fallback = fonts.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    let with = |first: &str| std::iter::once(first.to_string()).chain(fallback.iter().cloned()).collect::<Vec<_>>();
    fonts.families.insert(FontFamily::Proportional, with("barlow"));
    fonts.families.insert(FontFamily::Name("display".into()), with("bebas"));
    fonts.families.insert(FontFamily::Name("script".into()), with("pacifico"));
    fonts.families.insert(FontFamily::Name("strong".into()), with("barlow-semibold"));
    ctx.set_fonts(fonts);
    ctx.set_theme(egui::Theme::Dark);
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
        v.panel_fill = Color32::TRANSPARENT;
        v.window_fill = rgba(24, 15, 52, 250);
        v.extreme_bg_color = WELL;
        v.faint_bg_color = rgba(40, 26, 84, 160);
        v.hyperlink_color = accent();
        v.selection.bg_fill = rgba(255, 79, 160, 130);
        v.selection.stroke = Stroke::new(1.5, INK);
        let r = CornerRadius::same(10);
        let w = &mut v.widgets;
        w.noninteractive.fg_stroke = Stroke::new(1.0, INK);
        w.noninteractive.bg_stroke = Stroke::new(1.0, rgba(255, 255, 255, 26));
        w.noninteractive.corner_radius = r;
        w.inactive.bg_fill = Color32::from_rgb(0x24, 0x18, 0x4c);
        w.inactive.weak_bg_fill = Color32::from_rgb(0x24, 0x18, 0x4c);
        w.inactive.bg_stroke = Stroke::new(1.0, rgba(255, 255, 255, 34));
        w.inactive.fg_stroke = Stroke::new(1.0, INK);
        w.inactive.corner_radius = r;
        w.hovered.bg_fill = Color32::from_rgb(0x33, 0x22, 0x68);
        w.hovered.weak_bg_fill = Color32::from_rgb(0x33, 0x22, 0x68);
        w.hovered.bg_stroke = Stroke::new(1.0, accent());
        w.hovered.fg_stroke = Stroke::new(1.5, Color32::WHITE);
        w.hovered.corner_radius = r;
        w.active.bg_fill = rgba(255, 79, 160, 220);
        w.active.weak_bg_fill = rgba(255, 79, 160, 220);
        w.active.bg_stroke = Stroke::new(1.0, gold());
        w.active.fg_stroke = Stroke::new(1.5, Color32::WHITE);
        w.active.corner_radius = r;
        w.open = w.hovered;
    });
}

fn vgrad(m: &mut Mesh, r: Rect, top: Color32, bottom: Color32) {
    let i = m.vertices.len() as u32;
    m.colored_vertex(r.left_top(), top);
    m.colored_vertex(r.right_top(), top);
    m.colored_vertex(r.right_bottom(), bottom);
    m.colored_vertex(r.left_bottom(), bottom);
    m.add_triangle(i, i + 1, i + 2);
    m.add_triangle(i, i + 2, i + 3);
}

fn bez(a: Pos2, c: Pos2, b: Pos2, t: f32) -> Pos2 {
    let u = 1.0 - t;
    pos2(u * u * a.x + 2.0 * u * t * c.x + t * t * b.x, u * u * a.y + 2.0 * u * t * c.y + t * t * b.y)
}

/// A band along a line of points, as wide as `widths` says at each.
fn ribbon(m: &mut Mesh, pts: &[Pos2], widths: &[f32], col: Color32) {
    let n = pts.len();
    if n < 2 {
        return;
    }
    let base = m.vertices.len() as u32;
    for i in 0..n {
        let d = (pts[(i + 1).min(n - 1)] - pts[i.saturating_sub(1)]).normalized();
        let side = vec2(-d.y, d.x) * (widths[i] * 0.5);
        m.colored_vertex(pts[i] + side, col);
        m.colored_vertex(pts[i] - side, col);
    }
    for i in 0..(n as u32 - 1) {
        let k = base + i * 2;
        m.add_triangle(k, k + 1, k + 2);
        m.add_triangle(k + 1, k + 3, k + 2);
    }
}

fn palm(p: &Painter, base: Pos2, height: f32, lean: f32, col: Color32) {
    let mut m = Mesh::default();
    let top = base + vec2(lean * height * 0.30, -height);
    let ctl = base + vec2(lean * height * 0.02, -height * 0.55);
    let n = 28;
    let trunk: Vec<Pos2> = (0..=n).map(|i| bez(base, ctl, top, i as f32 / n as f32)).collect();
    let widths: Vec<f32> = (0..=n).map(|i| height * (0.048 - 0.022 * (i as f32 / n as f32))).collect();
    ribbon(&mut m, &trunk, &widths, col);
    for (k, a) in [170.0f32, 143.0, 116.0, 86.0, 57.0, 28.0, 2.0, 198.0, -22.0].iter().enumerate() {
        let a = (a + lean * 10.0).to_radians();
        let d = vec2(a.cos(), -a.sin());
        let len = height * 0.34 * (0.80 + 0.28 * hash(40 + k as u32));
        let end = top + d * len + vec2(0.0, len * 0.45);
        let c = top + d * len * 0.55 + vec2(0.0, -len * 0.24);
        let n = 20;
        let pts: Vec<Pos2> = (0..=n).map(|i| bez(top, c, end, i as f32 / n as f32)).collect();
        let ws: Vec<f32> = (0..=n).map(|i| height * 0.014 * (1.0 - i as f32 / n as f32).max(0.08)).collect();
        ribbon(&mut m, &pts, &ws, col);
        // the leaflets on both sides, hanging down
        for i in 2..n {
            let t = i as f32 / n as f32;
            let tan = (pts[i + 1] - pts[i - 1]).normalized();
            let nrm = vec2(-tan.y, tan.x);
            let ll = len * 0.17 * (1.0 - t * 0.6);
            for side in [-1.0f32, 1.0] {
                let tip = pts[i] + nrm * side * ll + tan * ll * 0.45 + vec2(0.0, ll * 0.6);
                let j = m.vertices.len() as u32;
                m.colored_vertex(pts[i] - tan * len * 0.02, col);
                m.colored_vertex(pts[i] + tan * len * 0.035, col);
                m.colored_vertex(tip, col);
                m.add_triangle(j, j + 1, j + 2);
            }
        }
    }
    p.add(Shape::mesh(m));
    for o in [vec2(-5.0, 6.0), vec2(5.0, 7.0), vec2(0.0, 11.0)] {
        p.circle_filled(top + o * (height / 420.0), height * 0.013, col);
    }
}

/// The city on the shore, in two clusters with the sun between them.
fn skyline(p: &Painter, r: Rect, horizon: f32, sun_x: f32, dx: f32) {
    let (w, h) = (r.width(), r.height());
    let body = Color32::from_rgb(0x1e, 0x08, 0x36);
    let (from, to) = (sun_x - w * 0.40, sun_x + w * 0.40);
    let mut x = from;
    let mut i = 0u32;
    while x < to {
        let bw = w * (0.011 + 0.018 * hash(500 + i));
        let peak = |at: f32| 1.0 - ((x - at).abs() / (w * 0.15)).min(1.0);
        let centre = peak(sun_x - w * 0.23).max(peak(sun_x + w * 0.25));
        let bh = h * (0.015 + 0.04 * hash(600 + i) + 0.13 * centre * (0.35 + 0.65 * hash(700 + i)));
        let b = Rect::from_min_max(pos2(x + dx, horizon - bh), pos2(x + dx + bw, horizon));
        p.rect_filled(b, 0.0, body);
        if bh > h * 0.11 && hash(1700 + i) > 0.5 {
            p.line_segment([pos2(b.center().x, b.top()), pos2(b.center().x, b.top() - bh * 0.18)], Stroke::new(1.5, body));
            p.circle_filled(pos2(b.center().x, b.top() - bh * 0.18), 1.6, rgba(255, 80, 120, 220));
        }
        let rows = (bh / 7.0) as u32;
        let cols = ((bw - 3.0) / 6.0).max(1.0) as u32;
        for k in 0..rows {
            for c in 0..cols {
                if hash(900 + i * 131 + k * 17 + c * 7) > 0.74 {
                    let win = Rect::from_min_size(pos2(b.left() + 2.5 + c as f32 * 6.0, b.top() + 4.0 + k as f32 * 7.0), vec2(2.0, 2.4));
                    if win.right() < b.right() && win.bottom() < horizon - 1.0 {
                        let lit = if hash(1300 + i + k + c) > 0.5 { rgba(255, 200, 120, 170) } else { rgba(255, 120, 210, 150) };
                        p.rect_filled(win, 0.0, lit);
                    }
                }
            }
        }
        x += bw + w * 0.003 * hash(800 + i);
        i += 1;
    }
}

/// How the sunset is shown.
#[derive(Clone, Copy, Debug)]
pub struct Look {
    /// Seconds: the sun's bands sink, the sea moves, the stars beat, the palms sway.
    pub t: f32,
    /// Where the pointer is over the picture, from -1 to 1 each way: what is near moves more than what is far.
    pub shift: Vec2,
    /// Where the sun stands, as a part of the picture's width.
    pub sun_x: f32,
    /// The sun's radius, when the picture's size is not to decide it.
    pub sun_r: Option<f32>,
    /// From 0 to 1: the sun swells and glows (the pointer is on it).
    pub swell: f32,
    pub left_palms: bool,
    /// A palm in front of the picture, at this part of its width (leaning to the left).
    pub palm_at: Option<f32>,
}

impl Default for Look {
    fn default() -> Look {
        Look { t: 0.0, shift: Vec2::ZERO, sun_x: 0.66, sun_r: None, swell: 0.0, left_palms: false, palm_at: Some(0.97) }
    }
}

/// Where the sun of a drawn sunset is.
#[derive(Clone, Copy, Debug)]
pub struct Sun {
    pub centre: Pos2,
    pub radius: f32,
}

/// The sunset: sky, stars, sun, city, sea, palms. Gives where its sun is.
pub fn scene(p: &Painter, r: Rect, look: Look) -> Sun {
    let (w, h) = (r.width(), r.height());
    let t = look.t;
    let horizon = r.top() + h * 0.60;
    let sky = [
        (0.00, Color32::from_rgb(0x0d, 0x04, 0x20)),
        (0.30, Color32::from_rgb(0x2c, 0x0b, 0x4d)),
        (0.55, Color32::from_rgb(0x6d, 0x1a, 0x73)),
        (0.76, Color32::from_rgb(0xc4, 0x2c, 0x6e)),
        (0.91, Color32::from_rgb(0xff, 0x6a, 0x4a)),
        (1.00, Color32::from_rgb(0xff, 0xb1, 0x5e)),
    ];
    let mut m = Mesh::default();
    let sky_h = horizon - r.top();
    for k in 0..sky.len() - 1 {
        let (t0, c0) = sky[k];
        let (t1, c1) = sky[k + 1];
        vgrad(&mut m, Rect::from_min_max(pos2(r.left() - 40.0, r.top() + sky_h * t0), pos2(r.right() + 40.0, r.top() + sky_h * t1)), c0, c1);
    }
    vgrad(&mut m, Rect::from_min_max(pos2(r.left() - 40.0, horizon), r.right_bottom() + vec2(40.0, 0.0)), Color32::from_rgb(0x3c, 0x10, 0x54), Color32::from_rgb(0x09, 0x04, 0x13));
    p.add(Shape::mesh(m));

    let far = -look.shift * 3.0;
    for i in 0..80u32 {
        let pos = pos2(r.left() + hash(i * 3) * w, r.top() + hash(i * 3 + 1).powf(1.7) * sky_h * 0.62) + far;
        let beat = 0.6 + 0.4 * (t * (0.5 + 1.4 * hash(i * 3 + 9)) + hash(i + 77) * 6.3).sin();
        p.circle_filled(pos, 0.6 + hash(i * 7 + 5) * 1.1, rgba(255, 240, 255, ((50.0 + hash(i * 3 + 2) * 170.0) * beat) as u8));
    }
    // now and then a star falls
    let turn = (t / 11.0).floor();
    let k = (t / 11.0).fract() / 0.06;
    if k < 1.0 {
        let n = turn as u32;
        let from = pos2(r.left() + (0.1 + 0.5 * hash(n * 5 + 31)) * w, r.top() + (0.05 + 0.25 * hash(n * 5 + 32)) * sky_h);
        let path = vec2(w * 0.22, sky_h * 0.20);
        let head = from + path * k;
        let glow = (k * std::f32::consts::PI).sin();
        p.line_segment([head - path * 0.16, head], Stroke::new(1.4, rgba(255, 240, 255, (150.0 * glow) as u8)));
        p.circle_filled(head, 1.5, rgba(255, 255, 255, (220.0 * glow) as u8));
    }

    // the sun: a glow, then bands from gold to pink with gaps that widen towards the sea and sink into it
    let sr = look.sun_r.unwrap_or((h * 0.25).min(w * 0.17)) * (1.0 + 0.07 * look.swell);
    let sc = pos2(r.left() + w * look.sun_x, horizon - sr * 0.30) - look.shift * 8.0;
    let breath = 0.5 + 0.5 * (t * 1.05).sin();
    for k in 1..=10 {
        p.circle_filled(sc, sr * (1.0 + (0.085 + 0.02 * look.swell) * k as f32), rgba(255, 90, 140, (7.0 + 2.5 * breath + 7.0 * look.swell) as u8));
    }
    let mut m = Mesh::default();
    let top = sc.y - sr;
    let stripes_from = sc.y - sr * 0.15;
    let period = sr * 0.17;
    let sink = t * period * 0.20;
    let mut y = top;
    while y < horizon.min(sc.y + sr) {
        let y1 = (y + 1.5).min(horizon);
        let ym = (y + y1) * 0.5;
        let dy = ym - sc.y;
        let half = (sr * sr - dy * dy).max(0.0).sqrt();
        let rel = (ym - stripes_from) / (sr * 1.15);
        let gap = rel > 0.0 && ((ym - stripes_from - sink).rem_euclid(period)) / period < 0.10 + rel * 0.5;
        if !gap && half > 0.0 {
            let col = mix(Color32::from_rgb(0xff, 0xe4, 0x8c), Color32::from_rgb(0xff, 0x3f, 0x8e), (ym - top) / (2.0 * sr));
            vgrad(&mut m, Rect::from_min_max(pos2(sc.x - half, y), pos2(sc.x + half, y1)), col, col);
        }
        y = y1;
    }
    p.add(Shape::mesh(m));

    skyline(p, r, horizon, r.left() + w * look.sun_x, -look.shift.x * 13.0);
    p.line_segment([pos2(r.left(), horizon), pos2(r.right(), horizon)], Stroke::new(1.5, rgba(255, 190, 130, 130)));
    // the sun on the water, and a few swells that drift
    for i in 0..15u32 {
        let k = i as f32 / 15.0;
        let y = horizon + 5.0 + k * k * (r.bottom() - horizon) * 0.7 + i as f32 * 3.0;
        let half = sr * (1.05 - k * 0.7) * (0.7 + 0.4 * hash(100 + i)) * (0.86 + 0.14 * (t * 1.7 + i as f32 * 1.3).sin());
        let x = sc.x + (t * 0.9 + i as f32 * 0.7).sin() * 3.0;
        let col = with_alpha(mix(Color32::from_rgb(0xff, 0xb8, 0x60), Color32::from_rgb(0xff, 0x3f, 0x8e), k), (160.0 * (1.0 - k)) as u8);
        p.line_segment([pos2(x - half, y), pos2(x + half, y)], Stroke::new(1.0 + 1.8 * (1.0 - k), col));
    }
    for i in 0..9u32 {
        let y = horizon + 16.0 + i as f32 * (r.bottom() - horizon) / 9.5;
        let len = w * (0.15 + 0.3 * hash(300 + i));
        let x0 = r.left() - len + (hash(200 + i) * w + t * (5.0 + 9.0 * hash(250 + i))).rem_euclid(w + len);
        p.line_segment([pos2(x0, y), pos2(x0 + len, y)], Stroke::new(1.0, rgba(190, 130, 255, 26)));
    }

    let dark = Color32::from_rgb(0x0b, 0x04, 0x14);
    let near = -look.shift.x * 24.0;
    let sway = |n: f32| 0.035 * (t * 0.7 + n).sin();
    if look.left_palms {
        palm(p, pos2(r.left() + w * 0.035 + near, r.bottom() + 10.0), h * 0.80, 0.55 + sway(0.0), dark);
        palm(p, pos2(r.left() + w * 0.115 + near, r.bottom() + 10.0), h * 0.56, 0.22 + sway(1.7), dark);
    }
    if let Some(x) = look.palm_at {
        palm(p, pos2(r.left() + w * x + near, r.bottom() + 10.0), h * 0.72, -0.5 + sway(3.1), dark);
    }

    // dusk over the lower part, so the panels read well
    let mut m = Mesh::default();
    vgrad(&mut m, Rect::from_min_max(pos2(r.left() - 40.0, r.top() + h * 0.30), r.right_bottom() + vec2(40.0, 0.0)), rgba(8, 3, 16, 0), rgba(8, 3, 16, 160));
    p.add(Shape::mesh(m));
    Sun { centre: sc, radius: sr }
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
    egui::Frame::NONE.fill(PANEL).stroke(Stroke::new(1.0, LINE)).corner_radius(CornerRadius::same(14)).inner_margin(egui::Margin::same(18))
}

/// One line of text, cut with an ellipsis where it would pass `max_width`.
pub fn elided(p: &Painter, text: &str, font: FontId, color: Color32, max_width: f32) -> Arc<egui::Galley> {
    let mut job = LayoutJob::simple_singleline(text.to_string(), font, color);
    job.wrap = TextWrapping { max_width: max_width.max(8.0), max_rows: 1, break_anywhere: true, overflow_character: Some('\u{2026}') };
    p.layout_job(job)
}

/// Text of at most `rows` lines within `max_width`, the last cut with an ellipsis.
pub fn wrapped(p: &Painter, text: &str, font: FontId, color: Color32, max_width: f32, rows: usize) -> Arc<egui::Galley> {
    let mut job = LayoutJob::simple(text.to_string(), font, color, max_width.max(8.0));
    job.wrap = TextWrapping { max_width: max_width.max(8.0), max_rows: rows, break_anywhere: false, overflow_character: Some('\u{2026}') };
    p.layout_job(job)
}

/// A small label in capitals with air between the letters.
pub fn spaced(p: &Painter, text: &str, size: f32, color: Color32) -> Arc<egui::Galley> {
    let format = TextFormat { font_id: display(size), color, extra_letter_spacing: size * 0.09, ..Default::default() };
    p.layout_job(LayoutJob::single_section(text.to_string(), format))
}

/// The fork's name on the banner: as large as fits `max_width`, from `size` down to 30, then cut.
pub fn title(p: &Painter, left_bottom: Pos2, text: &str, size: f32, max_width: f32) -> Rect {
    let wide = p.layout_no_wrap(text.to_string(), display(size), Color32::WHITE).size().x;
    let size = if wide > max_width { (size * max_width / wide).floor().max(30.0) } else { size };
    let g = elided(p, text, display(size), Color32::WHITE, max_width);
    let pos = left_bottom - vec2(0.0, g.size().y);
    p.galley(pos + vec2(0.0, 2.0), elided(p, text, display(size), rgba(0, 0, 0, 120), max_width), Color32::BLACK);
    let r = Rect::from_min_size(pos, g.size());
    p.galley(pos, g, Color32::WHITE);
    r
}

/// Chips from left to right, starting at `left_top`.
pub fn chips(p: &Painter, left_top: Pos2, items: &[(String, Color32)]) {
    let mut x = left_top.x;
    for (t, c) in items {
        let g = p.layout_no_wrap(t.clone(), display(14.5), *c);
        let w = g.size().x + 20.0;
        let r = Rect::from_min_size(pos2(x, left_top.y), vec2(w, 24.0));
        p.rect_filled(r, CornerRadius::same(12), mix(rgba(12, 6, 30, 225), *c, 0.14));
        p.rect_stroke(r, CornerRadius::same(12), Stroke::new(1.0, c.gamma_multiply(0.8)), StrokeKind::Inside);
        p.galley(r.center() - g.size() * 0.5 + vec2(0.0, 1.0), g, *c);
        x += w + 7.0;
    }
}

/// A row of choices of which one is on: `chosen` is its place in `options`.
pub fn segmented(ui: &mut egui::Ui, width: f32, options: &[String], chosen: &mut usize) {
    let (rect, _) = ui.allocate_exact_size(vec2(width, 30.0), Sense::hover());
    let p = ui.painter().clone();
    p.rect_filled(rect, CornerRadius::same(15), WELL);
    p.rect_stroke(rect, CornerRadius::same(15), Stroke::new(1.0, LINE), StrokeKind::Inside);
    let each = rect.width() / options.len().max(1) as f32;
    for (i, text) in options.iter().enumerate() {
        let r = Rect::from_min_size(pos2(rect.left() + each * i as f32, rect.top()), vec2(each, rect.height()));
        let resp = ui.interact(r, ui.scope_id().with(("segment", i)), Sense::click());
        let on = ui.ctx().animate_bool(resp.id.with("on"), *chosen == i);
        if on > 0.0 {
            let inner = r.shrink(3.0);
            gradient_rrect(
                &p,
                inner,
                12.0,
                with_alpha(pink(), (255.0 * on) as u8),
                with_alpha(ORANGE, (255.0 * on) as u8),
            );
        }
        let colour = if *chosen == i { ON_ACCENT } else if resp.hovered() { INK } else { MUTED };
        let g = p.layout_no_wrap(text.clone(), display(14.5), colour);
        p.galley(r.center() - g.size() * 0.5 + vec2(0.0, 1.0), g, colour);
        if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
            *chosen = i;
        }
    }
}

/// A small caption over a field.
pub fn caption(ui: &mut egui::Ui, text: &str) {
    ui.label(egui::RichText::new(text).font(display(16.0)).color(MUTED));
}

/// Pills from right to left, ending at `right_top`.
pub fn pills(p: &Painter, right_top: Pos2, items: &[(String, Color32)]) {
    let mut x = right_top.x;
    for (t, c) in items.iter().rev() {
        let g = p.layout_no_wrap(t.clone(), display(16.0), *c);
        let w = g.size().x + 24.0;
        let r = Rect::from_min_size(pos2(x - w, right_top.y), vec2(w, 28.0));
        p.rect_filled(r, CornerRadius::same(14), rgba(12, 6, 30, 200));
        p.rect_stroke(r, CornerRadius::same(14), Stroke::new(1.0, c.gamma_multiply(0.75)), StrokeKind::Inside);
        p.galley(r.center() - g.size() * 0.5 + vec2(0.0, 1.0), g, *c);
        x -= w + 8.0;
    }
}

pub enum Icon {
    Play,
    Stop,
}

/// The big button: a glowing pill. It grows under the pointer, gives under a press, a band of light crosses it,
/// and a click leaves a ring on it.
pub fn big_button(ui: &mut egui::Ui, size: Vec2, label: &str, icon: Icon, enabled: bool, left: Color32, right: Color32) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(size, if enabled { Sense::click() } else { Sense::hover() });
    let p = ui.painter();
    let f = fx::get(ui.ctx());
    let hover = ui.ctx().animate_bool_with_time(resp.id.with("hover"), enabled && resp.hovered(), 0.14);
    let press = ui.ctx().animate_bool_with_time(resp.id.with("press"), enabled && resp.is_pointer_button_down_on(), 0.07);
    let (a, b) = if enabled { (left, right) } else { (rgba(52, 40, 86, 230), rgba(64, 50, 100, 230)) };
    let r = fx::scaled(rect, 1.0 + 0.03 * hover - 0.05 * press);
    if enabled {
        let breath = if f.moving { fx::pulse(f.t, 3.2) } else { 0.5 };
        for (e, al) in [(12.0f32, 10.0f32), (7.0, 20.0), (3.5, 40.0)] {
            let e = e * (0.55 + 0.2 * breath + 0.4 * hover);
            p.rect_stroke(r.expand(e), CornerRadius::same((r.height() * 0.5 + e) as u8), Stroke::new(3.0, with_alpha(a, (al * (0.7 + 0.6 * hover)) as u8)), StrokeKind::Outside);
        }
    }
    gradient_rrect(p, r, r.height() * 0.5, a, b);
    p.rect_filled(
        Rect::from_min_max(r.left_top() + vec2(r.height() * 0.45, 4.0), pos2(r.right() - r.height() * 0.45, r.center().y - 3.0)),
        CornerRadius::same(10),
        rgba(255, 255, 255, (26.0 + 22.0 * hover) as u8),
    );
    if enabled && hover > 0.0 && f.moving {
        fx::sweep(p, r.shrink2(vec2(r.height() * 0.3, 0.0)), (f.t * 0.8).fract() as f32, 58);
        ui.ctx().request_repaint();
    }
    let fg = if enabled { ON_ACCENT } else { rgba(255, 255, 255, 120) };
    let g = p.layout_no_wrap(label.to_string(), display((rect.height() * 0.5).clamp(22.0, 36.0)), fg);
    let iw = (rect.height() * 0.31).clamp(14.0, 22.0);
    let x0 = r.center().x - (iw + 12.0 + g.size().x) * 0.5;
    let c = pos2(x0 + iw * 0.5, r.center().y);
    match icon {
        Icon::Play => {
            let s = iw * 0.5;
            p.add(Shape::convex_polygon(vec![c + vec2(-s * 0.75, -s), c + vec2(s, 0.0), c + vec2(-s * 0.75, s)], fg, Stroke::NONE));
        }
        Icon::Stop => {
            p.rect_filled(Rect::from_center_size(c, vec2(iw * 0.8, iw * 0.8)), CornerRadius::same(3), fg);
        }
    }
    p.galley(pos2(x0 + iw + 12.0, r.center().y - g.size().y * 0.5 + 2.0), g, fg);
    if enabled {
        fx::ripple(ui, &resp, r, r.height() * 0.5, Color32::WHITE);
    }
    resp.on_hover_cursor(if enabled { egui::CursorIcon::PointingHand } else { egui::CursorIcon::Default })
}

/// The window's icon: the striped sun over the sea on a dusk square (icon.rs).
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
/// brightens all of it (the chosen card, a card under the pointer), and with `beam` a light runs round it.
pub fn glow_card(ui: &egui::Ui, r: Rect, rad: f32, lit: f32, beam: bool) {
    let p = ui.painter();
    let f = fx::get(ui.ctx());
    fx::fill(p, r, rad, CARD_A, CARD_B);
    if let Some(at) = f.pointer.filter(|at| r.contains(*at)) {
        fx::light(
            &p.with_clip_rect(r.shrink(2.0)),
            at,
            250.0,
            with_alpha(violet(), 24),
        );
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
        p.rect_stroke(Rect::from_min_max(at(x0, y0), at(x1, y1)), CornerRadius::same((size * 0.12) as u8), st, StrokeKind::Middle);
    };
    match s {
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
            p.add(Shape::closed_line(vec![at(-0.9, -0.62), at(-0.25, -0.62), at(0.02, -0.34), at(0.9, -0.34), at(0.9, 0.66), at(-0.9, 0.66)], st));
        }
        Sign::Cube => {
            p.add(Shape::closed_line(vec![at(0.0, -0.92), at(0.8, -0.46), at(0.8, 0.46), at(0.0, 0.92), at(-0.8, 0.46), at(-0.8, -0.46)], st));
            line((0.0, 0.0), (0.0, 0.92));
            line((0.0, 0.0), (0.8, -0.46));
            line((0.0, 0.0), (-0.8, -0.46));
        }
        Sign::Gauge => {
            let arc: Vec<Pos2> = (0..=14).map(|k| (195.0 + 150.0 * k as f32 / 14.0).to_radians()).map(|a: f32| at(0.9 * a.cos(), 0.35 + 0.9 * a.sin())).collect();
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

/// The pages of the rail.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Nav {
    Play,
    Library,
    Settings,
}

/// The rail's three pages in one capsule: the light behind the chosen one slides to it. Gives the page that was
/// clicked.
pub fn rail_nav(ui: &mut egui::Ui, chosen: Nav) -> Option<Nav> {
    let items = [(Nav::Play, Sign::Play, "PLAY"), (Nav::Library, Sign::Grid, "LIBRARY"), (Nav::Settings, Sign::Sliders, "SETTINGS")];
    let (each, gap, pad) = (vec2(64.0, 60.0), 4.0, 4.0);
    let (rect, _) = ui.allocate_exact_size(vec2(each.x + pad * 2.0, (each.y + gap) * 3.0 - gap + pad * 2.0), Sense::hover());
    let p = ui.painter().clone();
    let f = fx::get(ui.ctx());
    p.rect_filled(rect, CornerRadius::same(24), rgba(255, 255, 255, 9));
    fx::lit_edge(&p, rect, 24.0, f, 0.25, false);
    let slot = |i: f32| Rect::from_min_size(pos2(rect.left() + pad, rect.top() + pad + i * (each.y + gap)), each);
    let at = items.iter().position(|(n, _, _)| *n == chosen).unwrap_or(0);
    let slid = ui.ctx().animate_value_with_time(ui.scope_id().with("rail-light"), at as f32, 0.22);
    let mark = slot(slid);
    fx::light(&p, mark.center(), 58.0, with_alpha(pink(), 44));
    gradient_rrect(
        &p,
        mark,
        20.0,
        with_alpha(pink(), 86),
        with_alpha(ORANGE, 58),
    );
    p.rect_stroke(
        mark,
        CornerRadius::same(20),
        Stroke::new(1.0, with_alpha(gold(), 130)),
        StrokeKind::Inside,
    );
    let mut clicked = None;
    for (i, (nav, s, label)) in items.iter().enumerate() {
        let r = slot(i as f32);
        let resp = ui.interact(r, ui.scope_id().with(("rail", i)), Sense::click());
        let hover = ui.ctx().animate_bool_with_time(resp.id.with("hover"), resp.hovered(), 0.12);
        let on = *nav == chosen;
        if !on && hover > 0.0 {
            p.rect_filled(r, CornerRadius::same(20), rgba(255, 255, 255, (14.0 * hover) as u8));
        }
        let col = if on { Color32::WHITE } else { mix(MUTED, Color32::WHITE, hover) };
        sign(&p, *s, pos2(r.center().x, r.top() + 22.0 - 2.0 * hover), 17.0, col);
        let g = p.layout_no_wrap(label.to_string(), display(12.5), col);
        p.galley(pos2(r.center().x - g.size().x * 0.5, r.bottom() - 21.0), g, col);
        fx::ripple(ui, &resp, r, 20.0, Color32::WHITE);
        if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() && !on {
            clicked = Some(*nav);
        }
    }
    // a string of small lights under the capsule, each on its own beat
    let (lights, _) = ui.allocate_exact_size(vec2(rect.width(), 14.0), Sense::hover());
    for (i, col) in [accent(), gold(), pink(), violet(), accent(), ORANGE]
        .iter()
        .enumerate()
    {
        let c = pos2(
            lights.left() + 11.0 + i as f32 * 10.0,
            lights.center().y + if i % 2 == 0 { 0.0 } else { 2.0 },
        );
        let beat = 0.45 + 0.55 * fx::pulse(f.t + i as f64 * 0.37, 2.1);
        fx::light(&p, c, 7.0, with_alpha(*col, (70.0 * beat) as u8));
        p.circle_filled(c, 2.0, with_alpha(*col, (90.0 + 165.0 * beat) as u8));
    }
    clicked
}

/// A page's heading: a small line in capitals over a large one.
pub fn heading(ui: &mut egui::Ui, small: &str, big: &str) {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 70.0), Sense::hover());
    let p = ui.painter();
    p.galley(
        pos2(r.left(), r.top() + 2.0),
        spaced(p, small, 12.5, accent()),
        accent(),
    );
    p.text(
        pos2(r.left(), r.top() + 18.0),
        Align2::LEFT_TOP,
        big,
        display(46.0),
        Color32::WHITE,
    );
}

/// A list of sections in a box (the settings page's left side): the light behind the chosen one slides to it.
/// Gives the place of the one that was clicked.
pub fn nav_list(ui: &mut egui::Ui, width: f32, items: &[&str], chosen: usize) -> Option<usize> {
    let (row, gap, pad) = (38.0, 4.0, 8.0);
    let (rect, _) = ui.allocate_exact_size(vec2(width, items.len() as f32 * (row + gap) - gap + pad * 2.0), Sense::hover());
    let p = ui.painter().clone();
    let f = fx::get(ui.ctx());
    p.rect_filled(rect, CornerRadius::same(16), PANEL);
    fx::lit_edge(&p, rect, 16.0, f, 0.12, false);
    let slot = |i: f32| Rect::from_min_size(pos2(rect.left() + pad, rect.top() + pad + i * (row + gap)), vec2(width - pad * 2.0, row));
    let slid = ui.ctx().animate_value_with_time(ui.scope_id().with("nav-light"), chosen as f32, 0.2);
    let mark = slot(slid);
    gradient_rrect(
        &p,
        mark,
        10.0,
        with_alpha(pink(), 92),
        with_alpha(ORANGE, 40),
    );
    p.rect_stroke(
        mark,
        CornerRadius::same(10),
        Stroke::new(1.0, with_alpha(gold(), 110)),
        StrokeKind::Inside,
    );
    p.rect_filled(
        Rect::from_min_size(mark.left_top() + vec2(0.0, 9.0), vec2(3.0, row - 18.0)),
        CornerRadius::same(2),
        gold(),
    );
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
    /// The thing to do here: the sun's colours.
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
                    Stroke::new(3.0, with_alpha(pink(), (46.0 * hover) as u8)),
                    StrokeKind::Outside,
                );
            }
            gradient_rrect(p, r, rad, pink(), ORANGE);
            if hover > 0.0 && f.moving {
                fx::sweep(p, r, (f.t * 0.85).fract() as f32, 58);
                ui.ctx().request_repaint();
            }
            ON_ACCENT
        }
        Kind::Plain => {
            p.rect_filled(
                r,
                CornerRadius::same(10),
                rgba(255, 255, 255, (13.0 + 14.0 * hover) as u8),
            );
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
    p.galley(r.center() - g.size() * 0.5 + vec2(0.0, 1.0), g, fg);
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
    p.rect_filled(rect, CornerRadius::same(14), WELL);
    if k > 0.0 {
        gradient_rrect(
            p,
            rect,
            14.0,
            with_alpha(pink(), (255.0 * k * dim) as u8),
            with_alpha(ORANGE, (255.0 * k * dim) as u8),
        );
    }
    p.rect_stroke(
        rect,
        CornerRadius::same(14),
        Stroke::new(
            1.0,
            mix(rgba(255, 255, 255, 40), gold(), k.max(hover) * dim),
        ),
        StrokeKind::Inside,
    );
    let c = pos2(
        rect.left() + 14.0 + (rect.width() - 28.0) * k,
        rect.center().y,
    );
    if on && enabled {
        fx::light(p, c, 18.0, with_alpha(gold(), 70));
    }
    p.circle_filled(c, 10.0 + hover, if enabled { Color32::WHITE } else { FAINT });
    enabled && resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
}

/// How wide a row of picks with these texts is.
pub fn picks_width<T: AsRef<str>>(ui: &egui::Ui, options: &[T]) -> f32 {
    options.iter().map(|t| ui.painter().layout_no_wrap(t.as_ref().to_string(), strong(13.0), INK).size().x + 22.0).sum::<f32>() + 6.0
}

/// A row of picks as wide as their texts: `chosen` is the place of the one that is on (none for a value the row
/// lacks), and the light behind it slides to another. Gives the place of another one when it was clicked.
pub fn picks(ui: &mut egui::Ui, salt: &str, options: &[&str], chosen: Option<usize>, enabled: bool) -> Option<usize> {
    let font = strong(13.0);
    let widths: Vec<f32> = options.iter().map(|t| ui.painter().layout_no_wrap(t.to_string(), font.clone(), INK).size().x + 22.0).collect();
    let total = widths.iter().sum::<f32>() + 6.0;
    let (rect, _) = ui.allocate_exact_size(vec2(total, 30.0), Sense::hover());
    let p = ui.painter().clone();
    p.rect_filled(rect, CornerRadius::same(9), WELL);
    p.rect_stroke(rect, CornerRadius::same(9), Stroke::new(1.0, LINE), StrokeKind::Inside);
    let lefts: Vec<f32> = widths.iter().scan(3.0, |x, w| { let at = *x; *x += w; Some(at) }).collect();
    let dim = if enabled { 1.0 } else { 0.45 };
    let id = ui.scope_id().with((salt, "light"));
    if let Some(i) = chosen.filter(|i| *i < options.len()) {
        // where the light is, from the row's left: it runs to the chosen pick
        let x = ui
            .ctx()
            .animate_value_with_time(id.with("x"), lefts[i], 0.15);
        let w = ui
            .ctx()
            .animate_value_with_time(id.with("w"), widths[i], 0.15);
        let r = Rect::from_min_size(
            pos2(rect.left() + x, rect.top() + 3.0),
            vec2(w, rect.height() - 6.0),
        );
        gradient_rrect(
            &p,
            r,
            7.0,
            with_alpha(pink(), (255.0 * dim) as u8),
            with_alpha(ORANGE, (255.0 * dim) as u8),
        );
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

/// One of the tiles under the Play page's picture: a sign, a value, what it is, and a quieter line; a click goes
/// to where it is set. It lifts under the pointer and a line grows under its text.
pub fn stat(ui: &mut egui::Ui, rect: Rect, salt: &str, s: Sign, value: &str, label: &str, sub: &str, tone: Color32) -> egui::Response {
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
    // an arrow up and to the right, and a line that grows under the pointer
    let a = pos2(r.right() - 16.0 + 2.0 * hover, r.top() + 20.0 - 2.0 * hover);
    let col = mix(rgba(255, 255, 255, 60), accent(), hover);
    p.line_segment([a + vec2(-7.0, 7.0), a], Stroke::new(1.6, col));
    p.line_segment([a + vec2(-6.0, 0.0), a], Stroke::new(1.6, col));
    p.line_segment([a + vec2(0.0, 6.0), a], Stroke::new(1.6, col));
    if hover > 0.0 {
        let y = r.bottom() - 7.0;
        hgrad(
            p,
            Rect::from_min_max(
                pos2(r.left() + 16.0, y),
                pos2(r.left() + 16.0 + (r.width() - 32.0) * hover, y + 2.0),
            ),
            pink(),
            ORANGE,
        );
    }
    fx::ripple(ui, &resp, r, 14.0, Color32::WHITE);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// What the Play page's sun stands for now.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CardMode {
    /// A click starts the game.
    Play,
    /// Something is being made ready or started.
    Busy,
    /// Something stands in the way (no game folder, not in the package).
    Blocked,
}

/// What stands on the sun: under the pointer a Play sign, while something runs a light that circles it, and when
/// a click would start the game a ring that leaves it now and then.
pub fn sun_sign(p: &Painter, sun: Sun, mode: CardMode, hover: f32, f: fx::Frame) {
    let (c, r) = (sun.centre, sun.radius);
    match mode {
        CardMode::Play => {
            if f.moving {
                let k = ((f.t / 2.6).fract() as f32 / 0.6).min(1.0);
                p.circle_stroke(
                    c,
                    r * (1.02 + 0.22 * k),
                    Stroke::new(
                        2.0,
                        with_alpha(gold(), (120.0 * (1.0 - k) * (1.0 - hover)) as u8),
                    ),
                );
            }
            if hover > 0.0 {
                p.circle_filled(c, r * 0.46, rgba(20, 6, 40, (150.0 * hover) as u8));
                p.circle_stroke(c, r * 0.46, Stroke::new(1.5, rgba(255, 255, 255, (190.0 * hover) as u8)));
                sign(p, Sign::Play, c + vec2(r * 0.03, 0.0), r * 0.36 * (0.8 + 0.2 * hover), rgba(255, 255, 255, (255.0 * hover) as u8));
            }
        }
        CardMode::Busy => {
            let turn = (f.t * 1.4) as f32;
            for (from, col) in [(turn, gold()), (turn + std::f32::consts::PI, accent())] {
                let arc: Vec<Pos2> = (0..=18)
                    .map(|k| from + 1.9 * k as f32 / 18.0)
                    .map(|a| c + vec2(a.cos(), a.sin()) * (r + 9.0))
                    .collect();
                p.add(Shape::line(arc, Stroke::new(2.5, col)));
            }
        }
        CardMode::Blocked => {
            p.circle_filled(c, r * 1.04, rgba(12, 6, 30, 150));
        }
    }
}

/// A small tag with a light in front that beats (the state of the Play page's picture).
pub fn tag(p: &Painter, left_top: Pos2, text: &str, col: Color32, f: fx::Frame) -> Rect {
    let g = p.layout_no_wrap(text.to_string(), display(12.5), Color32::WHITE);
    let r = Rect::from_min_size(left_top, vec2(g.size().x + 30.0, 22.0));
    p.rect_filled(r, CornerRadius::same(6), rgba(8, 3, 20, 178));
    let c = pos2(r.left() + 12.0, r.center().y);
    let beat = if f.moving { fx::pulse(f.t, 1.6) } else { 0.0 };
    p.circle_filled(c, 3.0 + 3.5 * beat, with_alpha(col, (90.0 * (1.0 - beat)) as u8));
    p.circle_filled(c, 3.0, col);
    p.galley(pos2(r.left() + 21.0, r.center().y - g.size().y * 0.5 + 1.0), g, Color32::WHITE);
    r
}

/// A small chip with a sign in front (the quick settings, closed).
pub fn chip(p: &Painter, r: Rect, text: &str) {
    p.rect_filled(r, CornerRadius::same(8), rgba(255, 255, 255, 13));
    p.circle_filled(pos2(r.left() + 11.0, r.center().y), 2.6, accent());
    let g = elided(p, text, strong(12.5), INK, r.width() - 26.0);
    p.galley(pos2(r.left() + 20.0, r.center().y - g.size().y * 0.5), g, INK);
}

/// The quick settings' frame: a deep pane of glass with a lit edge.
pub fn quick_frame(ui: &egui::Ui, r: Rect, lit: f32) {
    let p = ui.painter();
    p.rect_filled(r, CornerRadius::same(14), rgba(0x10, 0x08, 0x26, 236));
    fx::lit_edge(p, r, 14.0, fx::get(ui.ctx()), 0.45 + 0.4 * lit, false);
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
    sign(p, match tone { Tone::Good => Sign::Check, Tone::Warn => Sign::Warn, Tone::Bad => Sign::Cross }, c, 10.0, col);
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
    p.rect_filled(track, CornerRadius::same(4), WELL);
    hgrad(
        &p.with_clip_rect(track),
        track,
        with_alpha(ERROR, 46),
        with_alpha(SUCCESS, 46),
    );
    let band = Rect::from_min_max(
        pos2(x(low), track.top()),
        pos2(x(high).max(x(low) + 4.0), track.bottom()),
    );
    gradient_rrect(p, band, 4.0, pink(), ORANGE);
    if let Some(s) = slow {
        let c = pos2(x(s), track.top() - 2.0);
        p.add(Shape::convex_polygon(
            vec![c + vec2(-4.0, -6.0), c + vec2(4.0, -6.0), c],
            accent(),
            Stroke::NONE,
        ));
    }
    let mark = Rect::from_center_size(pos2(x(median), track.center().y), vec2(4.0, 18.0));
    p.rect_filled(
        mark.expand(2.0),
        CornerRadius::same(4),
        with_alpha(gold(), 70),
    );
    p.rect_filled(mark, CornerRadius::same(2), Color32::WHITE);
    let step = if top > 150.0 { 60.0 } else if top > 70.0 { 30.0 } else { 15.0 };
    let mut v = 0.0;
    while v <= top + 0.5 {
        let align = if v == 0.0 { Align2::LEFT_TOP } else if v + step > top + 0.5 && (top - v).abs() < 0.5 { Align2::RIGHT_TOP } else { Align2::CENTER_TOP };
        p.text(pos2(x(v), track.bottom() + 7.0), align, format!("{v:.0}"), body(11.5), FAINT);
        v += step;
    }
}
