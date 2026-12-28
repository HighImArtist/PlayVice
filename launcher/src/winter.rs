//! The Christmas pictures: a snowed-in village at night with a lit tree and a glass bauble hanging in front of it
//! (the bauble is the Play button), wrapped presents, fairy lights, and the snow that lies on the panels. All drawn
//! here from shapes, from the time and a number alone; no pictures and nothing of a game.

use eframe::egui::{Color32, Painter, Pos2, Rect, Shape, Stroke, StrokeKind, Vec2, epaint::Mesh, pos2, vec2};

use crate::fx::{self, light};
use crate::theme::{self, hash, mix, rgba, with_alpha};

/// The colours of the fairy lights.
pub const BULBS: [Color32; 5] = [
    Color32::from_rgb(0xff, 0x5c, 0x55),
    Color32::from_rgb(0xff, 0xd1, 0x66),
    Color32::from_rgb(0x62, 0xd6, 0x8b),
    Color32::from_rgb(0x74, 0xc4, 0xff),
    Color32::from_rgb(0xff, 0x9f, 0x5a),
];
const SNOW: Color32 = Color32::from_rgb(0xf4, 0xf8, 0xfb);
const WINDOW: Color32 = Color32::from_rgb(0xff, 0xc9, 0x62);

/// How many nights it is until Christmas, in words. `secs` is the time since 1970.
pub fn countdown(secs: u64) -> String {
    let stamp = crate::saves::stamp_of(secs);
    let (month, day) = (stamp[4..6].parse::<u32>().unwrap_or(0), stamp[6..8].parse::<u32>().unwrap_or(0));
    match (month, day) {
        (12, 24) => "It's Christmas Eve".into(),
        (12, 25 | 26) => "Merry Christmas".into(),
        (12, 31) => "Last night of the year".into(),
        (1, 1) => "Happy New Year".into(),
        (12, d) if d < 24 => format!("{} nights until Christmas", 25 - d),
        _ => "Welcome back".into(),
    }
}

/// A strip of ground or snow between two lines of points with the same number of points, soft along its top.
fn strip(p: &Painter, top: &[Pos2], bottom: &[Pos2], a: Color32, b: Color32) {
    let mut m = Mesh::default();
    for (t, u) in top.iter().zip(bottom) {
        m.colored_vertex(*t - vec2(0.0, 0.9), Color32::TRANSPARENT);
        m.colored_vertex(*t, a);
        m.colored_vertex(*u, b);
        m.colored_vertex(*u + vec2(0.0, 0.9), Color32::TRANSPARENT);
    }
    for i in 0..top.len().saturating_sub(1) as u32 {
        for row in 0..3 {
            let k = i * 4 + row;
            m.add_triangle(k, k + 1, k + 4);
            m.add_triangle(k + 1, k + 5, k + 4);
        }
    }
    p.add(Shape::mesh(m));
}

/// A hill over the width of `r` down to its bottom: `y` gives its top at each part (0 to 1) of the width.
fn hill(p: &Painter, r: Rect, a: Color32, b: Color32, y: impl Fn(f32) -> f32) {
    let n = 48;
    let at = |i: usize| i as f32 / n as f32;
    let top: Vec<Pos2> = (0..=n).map(|i| pos2(r.left() + r.width() * at(i), y(at(i)))).collect();
    let bottom: Vec<Pos2> = top.iter().map(|q| pos2(q.x, r.bottom().max(q.y))).collect();
    strip(p, &top, &bottom, a, b);
}

/// The snow that lies on a panel's top edge.
pub fn snow_cap(p: &Painter, r: Rect, rad: f32, seed: u32) {
    let (x0, x1) = (r.left() + rad * 0.45, r.right() - rad * 0.45);
    let w = x1 - x0;
    if w < 40.0 {
        return;
    }
    let n = (w / 6.0).ceil() as usize;
    let s = hash(seed.wrapping_mul(31) + 7) * 40.0;
    let (mut top, mut bottom) = (Vec::with_capacity(n + 1), Vec::with_capacity(n + 1));
    for i in 0..=n {
        let x = x0 + w * i as f32 / n as f32;
        let edge = ((x - x0).min(x1 - x) / 26.0).clamp(0.0, 1.0);
        let round = (edge * (2.0 - edge)).sqrt();
        let up = 3.6 + 2.0 * (x * 0.019 + s).sin() + 1.4 * (x * 0.047 + s * 2.3).sin();
        let drip = ((x * 0.061 + s * 1.7).sin() * (x * 0.021 + s).cos()).max(0.0);
        top.push(pos2(x, r.top() + 1.0 - round * up));
        bottom.push(pos2(x, r.top() + 1.0 + round * (1.6 + 6.5 * drip * drip)));
    }
    strip(p, &top, &bottom, SNOW, Color32::from_rgb(0xc3, 0xd7, 0xe4));
}

/// One fairy light, hanging under `c`. `beat` (0 to 1) is how bright it is.
fn bulb(p: &Painter, c: Pos2, size: f32, col: Color32, beat: f32) {
    light(p, c + vec2(0.0, size), size * 5.0, with_alpha(col, (30.0 + 74.0 * beat) as u8));
    p.rect_filled(Rect::from_center_size(c, vec2(size * 0.9, size * 0.8)), 1.0, rgba(24, 40, 38, 255));
    p.circle_filled(c + vec2(0.0, size), size * 0.85, mix(mix(col, Color32::BLACK, 0.35), mix(col, Color32::WHITE, 0.25), beat));
}

fn beat(t: f64, i: u32) -> f32 {
    fx::pulse(t + hash(i * 7 + 3) as f64 * 5.0, 1.9 + hash(i * 7 + 4) as f64 * 1.8)
}

/// A string of fairy lights from `x0` to `x1` that hangs in bows from the height `y`.
pub fn garland(p: &Painter, x0: f32, x1: f32, y: f32, t: f64) {
    let bows = ((x1 - x0) / 170.0).round().max(1.0);
    let each = (x1 - x0) / bows;
    let mut n = 0u32;
    for b in 0..bows as u32 {
        let from = x0 + each * b as f32;
        let deep = 11.0 + 5.0 * hash(b * 5 + 2);
        let at = |k: f32| pos2(from + each * k, y + 4.0 * k * (1.0 - k) * deep);
        let wire: Vec<Pos2> = (0..=14).map(|i| at(i as f32 / 14.0)).collect();
        p.add(Shape::line(wire, Stroke::new(1.2, rgba(8, 22, 22, 255))));
        for i in 0..6 {
            bulb(p, at((i as f32 + 0.5) / 6.0), 3.2, BULBS[(n % 5) as usize], beat(t, n));
            n += 1;
        }
    }
}

/// Fairy lights round a rounded rectangle: the card that is chosen.
pub fn lights_round(p: &Painter, r: Rect, rad: f32, t: f64) {
    let pts = fx::outline(r, rad);
    let wire: Vec<Pos2> = pts.iter().map(|(q, _)| *q).collect();
    let total: f32 = (0..wire.len()).map(|i| (wire[(i + 1) % wire.len()] - wire[i]).length()).sum();
    let count = (total / 30.0).round().max(4.0);
    p.add(Shape::closed_line(wire.clone(), Stroke::new(1.6, rgba(20, 60, 48, 255))));
    let (mut done, mut next, mut n) = (0.0, 0.0, 0u32);
    for i in 0..wire.len() {
        let (a, b) = (wire[i], wire[(i + 1) % wire.len()]);
        let len = (b - a).length();
        while next < done + len && n < count as u32 {
            let c = a + (b - a) * ((next - done) / len.max(0.01));
            let (col, k) = (BULBS[(n % 5) as usize], beat(t, n));
            light(p, c, 13.0, with_alpha(col, (24.0 + 70.0 * k) as u8));
            p.circle_filled(c, 2.9, mix(mix(col, Color32::BLACK, 0.3), mix(col, Color32::WHITE, 0.3), k));
            next += total / count;
            n += 1;
        }
        done += len;
    }
}

/// Snow that falls over `r`: `many` flakes, the near ones larger and faster. They step aside for the pointer.
pub fn snowfall(p: &Painter, r: Rect, t: f32, many: u32, strength: f32, pointer: Option<Pos2>) {
    let (w, h) = (r.width(), r.height() + 24.0);
    for i in 0..many {
        let near = hash(i * 11 + 1);
        let fall = (hash(i * 11 + 2) * h + t * (10.0 + 30.0 * near)).rem_euclid(h);
        let sway = (t * (0.3 + 0.6 * hash(i * 11 + 3)) + hash(i * 11 + 4) * 6.3).sin() * (6.0 + 12.0 * near);
        let x = (hash(i * 11 + 5) * w + sway + t * 3.0).rem_euclid(w);
        let mut c = pos2(r.left() + x, r.top() - 12.0 + fall);
        if let Some(at) = pointer {
            let d = c - at;
            let far = d.length();
            if far < 130.0 && far > 0.5 {
                c += d / far * (1.0 - far / 130.0).powi(2) * 30.0;
            }
        }
        p.circle_filled(c, 0.7 + 1.7 * near * near, with_alpha(SNOW, ((60.0 + 140.0 * near) * strength) as u8));
    }
}

/// A fir with snow on its branches, `h` high, standing at `base`.
fn fir(p: &Painter, base: Pos2, h: f32, col: Color32, snow: Color32) {
    let trunk = Rect::from_min_max(base + vec2(-h * 0.03, -h * 0.12), base + vec2(h * 0.03, 0.0));
    p.rect_filled(trunk, 0.0, mix(col, Color32::from_rgb(0x3a, 0x22, 0x18), 0.6));
    let tiers = 4;
    for k in 0..tiers {
        let u = k as f32 / tiers as f32;
        let (top, wide) = (base.y - h * (0.46 + 0.18 * u + 0.12 * u), h * (0.30 - 0.19 * u));
        let low = base.y - h * (0.10 + 0.235 * u);
        let tip = pos2(base.x, top.min(low - h * 0.2));
        p.add(Shape::convex_polygon(
            vec![tip, pos2(base.x + wide, low), pos2(base.x, low + h * 0.035), pos2(base.x - wide, low)],
            col,
            Stroke::NONE,
        ));
        let s = 0.42;
        let (sx, sy) = (wide * s, tip.y + (low - tip.y) * s);
        p.add(Shape::convex_polygon(
            vec![tip, pos2(base.x + sx, sy), pos2(base.x, sy - h * 0.03), pos2(base.x - sx, sy)],
            snow,
            Stroke::NONE,
        ));
    }
}

/// A row of firs along a hill.
fn wood(p: &Painter, r: Rect, seed: u32, many: u32, size: f32, col: Color32, snow: Color32, y: impl Fn(f32) -> f32) {
    for i in 0..many {
        let k = (i as f32 + 0.2 + 0.7 * hash(seed + i * 3)) / many as f32;
        fir(p, pos2(r.left() + r.width() * k, y(k) + 3.0), size * (0.6 + 0.6 * hash(seed + i * 3 + 1)), col, snow);
    }
}

/// The night ground behind the pages: a sky with a few stars, snowed hills with firs at the window's foot, snow,
/// and a warm light at the pointer.
pub fn backdrop(p: &Painter, r: Rect, f: fx::Frame) {
    fx::ground(p, r);
    let (w, h, t) = (r.width(), r.height(), f.t as f32);
    for i in 0..60u32 {
        let c = pos2(r.left() + hash(i * 3 + 11) * w, r.top() + hash(i * 3 + 12).powf(1.4) * h * 0.6);
        let k = 0.55 + 0.45 * (t * (0.4 + 1.3 * hash(i * 3 + 13)) + hash(i + 400) * 6.3).sin();
        p.circle_filled(c, 0.5 + hash(i * 7 + 5) * 0.8, rgba(255, 246, 226, (20.0 + 90.0 * hash(i * 5 + 2) * k) as u8));
    }
    let set = theme::set();
    let [top, _, low] = set.sky;
    let frost = mix(top, Color32::from_rgb(0x5a, 0x9c, 0xc4), 0.42);
    let far = mix(low, frost, 0.30);
    let near = mix(low, frost, 0.48);
    let one = |k: f32| r.bottom() - h * (0.13 + 0.035 * (k * 5.0 + 0.6).sin() + 0.015 * (k * 13.0).sin());
    let two = |k: f32| r.bottom() - h * (0.065 + 0.03 * (k * 4.0 + 2.6).sin());
    wood(p, r, 900, 17, h * 0.085, mix(low, top, 0.55), mix(low, frost, 0.42), one);
    hill(p, r, far, mix(far, low, 0.6), one);
    wood(p, r, 950, 9, h * 0.13, mix(low, top, 0.35), mix(low, frost, 0.62), two);
    hill(p, r, near, mix(near, low, 0.4), two);
    if let Some(at) = f.pointer.filter(|at| r.contains(*at)) {
        light(p, at, 220.0, with_alpha(theme::gold(), 15));
    }
    snowfall(p, r, t, 90, 0.42, f.pointer);
}

/// How the village is shown.
#[derive(Clone, Copy, Debug)]
pub struct Look {
    /// Seconds: the snow falls, the lights beat, the smoke rises, the sleigh passes the moon.
    pub t: f64,
    /// Where the pointer is over the picture, from -1 to 1 each way: what is near moves more than what is far.
    pub shift: Vec2,
    /// Which village: another number has its houses, trees and hills elsewhere.
    pub seed: u32,
    /// Where the moon, the church and the big tree stand, as parts of the picture's width.
    pub moon: f32,
    pub church: f32,
    pub tree: f32,
    /// The size of what is in it: 1 on the Play page.
    pub scale: f32,
}

fn house(p: &Painter, at: Pos2, w: f32, h: f32, seed: u32, t: f64) {
    let walls = [
        Color32::from_rgb(0x5a, 0x2f, 0x2a),
        Color32::from_rgb(0x3c, 0x43, 0x4c),
        Color32::from_rgb(0x6b, 0x4a, 0x32),
        Color32::from_rgb(0x2f, 0x4a, 0x47),
    ];
    let wall = walls[(hash(seed) * 4.0) as usize % 4];
    let body = Rect::from_min_max(at + vec2(-w * 0.5, -h), at + vec2(w * 0.5, 4.0));
    let peak = pos2(at.x, body.top() - w * 0.46);
    let over = w * 0.10;
    // smoke from the chimney, that drifts and thins out
    let pipe = pos2(at.x + w * 0.24, body.top() - w * 0.24);
    p.rect_filled(
        Rect::from_min_max(pipe + vec2(-w * 0.055, -w * 0.24), pipe + vec2(w * 0.055, w * 0.1)),
        0.0,
        mix(wall, Color32::BLACK, 0.3),
    );
    for i in 0..5u32 {
        let k = ((t * 0.11) as f32 + i as f32 / 5.0 + hash(seed + 40)).fract();
        p.circle_filled(
            pipe + vec2(k * w * 0.4 + (k * 7.0 + seed as f32).sin() * w * 0.05, -w * 0.27 - k * w * 0.85),
            w * (0.04 + 0.10 * k),
            rgba(214, 226, 236, (46.0 * (1.0 - k) * (k * 6.0).min(1.0)) as u8),
        );
    }
    p.add(Shape::convex_polygon(
        vec![
            pos2(body.left(), body.bottom()),
            body.left_top(),
            peak + vec2(0.0, over * 0.5),
            body.right_top(),
            pos2(body.right(), body.bottom()),
        ],
        wall,
        Stroke::NONE,
    ));
    // the snow on the two halves of the roof
    let thick = w * 0.11;
    for side in [-1.0f32, 1.0] {
        let eave = pos2(at.x + side * (w * 0.5 + over), body.top() + over * 0.9);
        p.add(Shape::convex_polygon(
            vec![
                peak - vec2(0.0, thick),
                eave - vec2(side * over * 0.2, thick * 0.8),
                eave + vec2(0.0, thick * 0.15),
                peak + vec2(0.0, thick * 0.25),
            ],
            if side < 0.0 { SNOW } else { Color32::from_rgb(0xcf, 0xde, 0xe9) },
            Stroke::NONE,
        ));
    }
    // lit windows, one of them now and then with somebody passing, and a door with a wreath
    let cols = if w > 42.0 { 3 } else { 2 };
    for c in 0..cols {
        let x = body.left() + w * (c as f32 + 0.5) / cols as f32;
        let win = Rect::from_center_size(pos2(x, body.top() + h * 0.40), vec2(w * 0.17, h * 0.30));
        if cols == 3 && c == 1 {
            let door = Rect::from_min_max(pos2(x - w * 0.085, body.bottom() - h * 0.62), pos2(x + w * 0.085, body.bottom()));
            p.rect_filled(door, 1.0, mix(theme::berry(), Color32::BLACK, 0.25));
            p.circle_stroke(
                door.center_top() + vec2(0.0, h * 0.16),
                w * 0.045,
                Stroke::new((w * 0.03).max(1.0), Color32::from_rgb(0x3e, 0x9a, 0x66)),
            );
            continue;
        }
        let glow = 0.86 + 0.14 * (t * 1.3 + hash(seed + c) as f64 * 9.0).sin() as f32;
        light(p, win.center(), w * 0.42, with_alpha(WINDOW, (74.0 * glow) as u8));
        p.rect_filled(win, 1.0, mix(Color32::from_rgb(0xd8, 0x86, 0x32), WINDOW, glow));
        let bar = Stroke::new((w * 0.018).max(0.8), mix(wall, Color32::BLACK, 0.35));
        p.line_segment([win.center_top(), win.center_bottom()], bar);
        p.line_segment([win.left_center(), win.right_center()], bar);
    }
}

fn church(p: &Painter, at: Pos2, h: f32, t: f64) {
    let wall = Color32::from_rgb(0x46, 0x4d, 0x57);
    let w = h * 0.20;
    house(p, at + vec2(h * 0.24, 0.0), h * 0.42, h * 0.27, 17, t);
    p.rect_filled(Rect::from_min_max(at + vec2(-w * 0.5, -h * 0.62), at + vec2(w * 0.5, 4.0)), 0.0, wall);
    let top = at + vec2(0.0, -h);
    p.add(Shape::convex_polygon(vec![top, at + vec2(w * 0.68, -h * 0.60), at + vec2(-w * 0.68, -h * 0.60)], SNOW, Stroke::NONE));
    p.add(Shape::convex_polygon(
        vec![top, at + vec2(w * 0.68, -h * 0.60), at + vec2(0.0, -h * 0.60)],
        Color32::from_rgb(0xc6, 0xd7, 0xe4),
        Stroke::NONE,
    ));
    p.circle_filled(top, (h * 0.014).max(1.2), theme::gold());
    let c = at + vec2(0.0, -h * 0.46);
    light(p, c, h * 0.12, with_alpha(WINDOW, 90));
    p.circle_filled(c, h * 0.036, WINDOW);
}

/// The sleigh with its reindeer, as a small dark shape. `at` is the sleigh, `u` its size.
fn sleigh(p: &Painter, at: Pos2, u: f32, t: f32, col: Color32) {
    let st = Stroke::new((u * 0.10).max(1.0), col);
    let line = |a: Vec2, b: Vec2| {
        p.line_segment([at + a * u, at + b * u], st);
    };
    p.add(Shape::convex_polygon(
        vec![
            at + vec2(-1.0, -0.75) * u,
            at + vec2(-0.75, 0.1) * u,
            at + vec2(0.55, 0.1) * u,
            at + vec2(0.85, -0.45) * u,
            at + vec2(0.3, -0.25) * u,
        ],
        col,
        Stroke::NONE,
    ));
    line(vec2(-1.0, 0.38), vec2(0.9, 0.38));
    line(vec2(0.9, 0.38), vec2(1.12, 0.12));
    line(vec2(-0.5, 0.1), vec2(-0.5, 0.38));
    line(vec2(0.4, 0.1), vec2(0.4, 0.38));
    // who drives it, with a sack behind
    p.circle_filled(at + vec2(-0.1, -0.5) * u, u * 0.36, col);
    p.circle_filled(at + vec2(-0.02, -0.95) * u, u * 0.20, col);
    p.add(Shape::convex_polygon(
        vec![at + vec2(-0.22, -1.0) * u, at + vec2(0.18, -1.02) * u, at + vec2(-0.30, -1.45) * u],
        col,
        Stroke::NONE,
    ));
    p.circle_filled(at + vec2(-0.72, -0.72) * u, u * 0.42, col);
    for i in 0..3 {
        let c = at + vec2(2.3 + i as f32 * 1.55, -0.32 - 0.22 * i as f32 + 0.08 * (t * 5.0 + i as f32 * 1.4).sin()) * u;
        let leg = (t * 7.0 + i as f32 * 1.4).sin() * 0.22;
        p.line_segment(
            [if i == 0 { at + vec2(0.85, -0.4) * u } else { c - vec2(1.1, -0.1) * u }, c],
            Stroke::new((u * 0.05).max(0.7), col),
        );
        p.rect_filled(Rect::from_center_size(c, vec2(u * 0.95, u * 0.36)), (u * 0.18).round(), col);
        for (x, s) in [(-0.38f32, 1.0f32), (-0.28, -1.0), (0.30, 1.0), (0.40, -1.0)] {
            p.line_segment([c + vec2(x, 0.1) * u, c + vec2(x + leg * s, 0.62) * u], st);
        }
        let head = c + vec2(0.66, -0.48) * u;
        p.line_segment([c + vec2(0.36, -0.05) * u, head], Stroke::new(u * 0.2, col));
        p.circle_filled(head + vec2(0.08, 0.02) * u, u * 0.15, col);
        for s in [-0.16f32, 0.10] {
            p.line_segment([head, head + vec2(s, -0.44) * u], Stroke::new((u * 0.06).max(0.7), col));
            p.line_segment(
                [head + vec2(s * 0.6, -0.26) * u, head + vec2(s * 0.6 + 0.16, -0.40) * u],
                Stroke::new((u * 0.05).max(0.6), col),
            );
        }
        if i == 2 {
            light(p, head + vec2(0.24, 0.04) * u, u * 0.6, rgba(255, 70, 60, 150));
            p.circle_filled(head + vec2(0.24, 0.04) * u, (u * 0.08).max(1.2), Color32::from_rgb(0xff, 0x4a, 0x40));
        }
    }
}

fn star(p: &Painter, c: Pos2, r: f32, col: Color32) {
    // five kites, each of them convex: a filled star is not
    for i in 0..5 {
        let a = |k: f32| (k * 36.0 - 90.0).to_radians();
        let at = |k: f32, r: f32| c + vec2(a(k).cos(), a(k).sin()) * r;
        let k = i as f32 * 2.0;
        p.add(Shape::convex_polygon(vec![c, at(k - 1.0, r * 0.45), at(k, r), at(k + 1.0, r * 0.45)], col, Stroke::new(0.6, col)));
    }
}

/// The big tree on the square: seven layers of branches with snow, strings of lights, glass balls and a star.
fn big_tree(p: &Painter, base: Pos2, h: f32, t: f64) {
    let (dark, lit) = (Color32::from_rgb(0x12, 0x3d, 0x2e), Color32::from_rgb(0x1f, 0x5a, 0x41));
    light(p, base - vec2(0.0, h * 0.45), h * 0.75, with_alpha(WINDOW, 40));
    p.rect_filled(
        Rect::from_min_max(base + vec2(-h * 0.035, -h * 0.14), base + vec2(h * 0.035, 2.0)),
        0.0,
        Color32::from_rgb(0x3b, 0x24, 0x1a),
    );
    let tiers = 7;
    let half = |u: f32| h * (0.335 * (1.0 - u) + 0.045);
    for k in 0..tiers {
        let u = k as f32 / tiers as f32;
        let low = base.y - h * (0.09 + 0.80 * u);
        let (wide, tall) = (half(u), h * (0.25 - 0.06 * u));
        let tip = pos2(base.x, low - tall);
        // the edge below hangs in points: one kite for each, dark to the right
        let points = 7;
        for i in 0..points {
            let x = |j: f32| base.x - wide + 2.0 * wide * j / points as f32;
            let (a, b) = (i as f32, i as f32 + 1.0);
            let bow = |j: f32| low - -(h * 0.028 * (1.0 - ((j / points as f32) * 2.0 - 1.0).abs()));
            let col = mix(lit, dark, (i as f32 / (points - 1) as f32 * 0.8 + 0.2 * hash(k * 9 + i)).clamp(0.0, 1.0));
            p.add(Shape::convex_polygon(
                vec![
                    tip,
                    pos2(x(b), bow(b) - h * 0.012),
                    pos2((x(a) + x(b)) * 0.5, bow(a + 0.5) + h * 0.022),
                    pos2(x(a), bow(a) - h * 0.012),
                ],
                col,
                Stroke::new(0.8, col),
            ));
        }
        for i in 0..4u32 {
            let q = hash(k * 31 + i * 5 + 3) * 1.7 - 0.85;
            let c = pos2(base.x + q * wide * 0.92, low - h * 0.012 - (1.0 - q.abs()) * h * 0.016);
            let s = h * (0.020 + 0.016 * hash(k * 31 + i * 5 + 4));
            p.add(Shape::convex_polygon(
                vec![
                    c + vec2(-s * 1.5, 0.0),
                    c + vec2(-s * 0.6, -s * 0.75),
                    c + vec2(s * 0.7, -s * 0.7),
                    c + vec2(s * 1.5, 0.0),
                    c + vec2(0.0, s * 0.45),
                ],
                rgba(236, 244, 249, 225),
                Stroke::NONE,
            ));
        }
    }
    // the lights go round it, lower at the front than at its sides
    let mut n = 0u32;
    for k in 0..6 {
        let u = 0.05 + k as f32 * 0.145;
        let wide = half(u) * 0.80;
        let count = (4 + (6 - k)) as u32;
        for i in 0..count {
            let q = (i as f32 + 0.5) / count as f32 * 2.0 - 1.0;
            let c = pos2(base.x + q * wide, base.y - h * (0.15 + 0.80 * u) + (1.0 - q * q) * h * 0.035 + q * h * 0.018);
            let (col, b) = (BULBS[(n % 5) as usize], beat(t, n + 60));
            light(p, c, h * 0.050, with_alpha(col, (50.0 + 130.0 * b) as u8));
            p.circle_filled(c, (h * 0.0105).max(1.1), mix(col, Color32::WHITE, 0.15 + 0.45 * b));
            n += 1;
        }
    }
    let top = base - vec2(0.0, h * 1.03);
    light(p, top, h * 0.22, with_alpha(theme::gold(), (90.0 + 50.0 * fx::pulse(t, 3.4)) as u8));
    star(p, top, h * 0.058, Color32::from_rgb(0xff, 0xdc, 0x7c));
}

/// The village at night.
pub fn village(p: &Painter, r: Rect, look: Look) {
    let (w, h, t, u) = (r.width(), r.height(), look.t, look.scale);
    let s = look.seed;
    let [top, mid, _] = theme::set().sky;
    // snow in the shade of the night
    let shade = mix(top, Color32::from_rgb(0x5a, 0x9c, 0xc4), 0.42);
    let glow = mix(shade, theme::set().moon, 0.10);
    let mut m = Mesh::default();
    let line = r.top() + h * 0.70;
    let half = r.top() + h * 0.34;
    fx::quad(&mut m, Rect::from_min_max(r.min, pos2(r.right(), half)), mix(top, Color32::BLACK, 0.35), mix(top, mid, 0.2));
    fx::quad(&mut m, Rect::from_min_max(pos2(r.left(), half), pos2(r.right(), line)), mix(top, mid, 0.2), glow);
    fx::quad(&mut m, Rect::from_min_max(pos2(r.left(), line), r.max), glow, glow);
    p.add(Shape::mesh(m));
    let depth = |k: f32| -look.shift * k;
    for i in 0..(70.0 * (w * h / 380_000.0).clamp(0.3, 1.0)) as u32 {
        let c = pos2(r.left() + hash(s + i * 3) * w, r.top() + hash(s + i * 3 + 1).powf(1.4) * h * 0.5) + depth(2.0);
        let k = 0.6 + 0.4 * (t as f32 * (0.5 + 1.4 * hash(i * 3 + 9)) + hash(i + 77) * 6.3).sin();
        p.circle_filled(c, 0.6 + hash(i * 7 + 5) * 0.9, rgba(255, 250, 235, ((50.0 + hash(i * 3 + 2) * 170.0) * k) as u8));
    }

    // the moon, and the sleigh that passes it now and then
    let mr = 46.0 * u;
    let mc = pos2(r.left() + w * look.moon, r.top() + h * 0.27) + depth(4.0);
    light(p, mc, mr * 3.4, with_alpha(theme::set().moon, 58));
    p.circle_filled(mc, mr, theme::set().moon);
    for (x, y, k) in [(-0.35f32, -0.25f32, 0.20f32), (0.28, 0.20, 0.26), (0.10, -0.48, 0.12), (-0.18, 0.42, 0.14)] {
        p.circle_filled(mc + vec2(x, y) * mr, mr * k, rgba(150, 150, 140, 30));
    }
    let k = ((t + 13.0) / 26.0).fract() as f32 / 0.42;
    if k < 1.0 {
        let x = mc.x - w * 0.42 + w * 0.84 * k;
        let y = mc.y + mr * 0.35 - (k * std::f32::consts::PI).sin() * h * 0.05;
        let clear = (k.min(1.0 - k) * 8.0).min(1.0);
        sleigh(p, pos2(x, y), 9.5 * u, t as f32, with_alpha(mix(top, Color32::BLACK, 0.55), (255.0 * clear) as u8));
    }

    // far mountains, a wooded ridge, the village on its hill, and the snow in front
    let far = r.translate(depth(5.0));
    let peaks = |k: f32| {
        let a = (k * 5.3 + hash(s + 1) * 6.0).sin().abs();
        let b = (k * 11.7 + hash(s + 2) * 6.0).sin().abs();
        r.top() + h * (0.64 - 0.15 * a - 0.06 * b)
    };
    let cold = mix(shade, SNOW, 0.20);
    let wide = Rect::from_min_max(far.min - vec2(30.0, 0.0), far.max + vec2(30.0, 30.0));
    hill(p, wide, cold, mix(shade, mid, 0.15), peaks);
    let ridge = |k: f32| r.top() + h * (0.66 + 0.025 * (k * 7.0 + hash(s + 3) * 6.0).sin()) - look.shift.y * 3.0;
    wood(p, wide, s + 200, (w / (24.0 * u)) as u32, 46.0 * u, mix(top, mid, 0.5), mix(shade, SNOW, 0.45), ridge);
    hill(p, wide, mix(shade, SNOW, 0.34), mix(shade, SNOW, 0.22), ridge);

    let near = Rect::from_min_max(r.min - vec2(40.0, 0.0), r.max + vec2(40.0, 30.0)).translate(vec2(-look.shift.x * 12.0, 0.0));
    let square = |k: f32| r.top() + h * (0.775 + 0.018 * (k * 6.0 + hash(s + 4) * 6.0).sin());
    // a church with its houses round it, the ones at the back smaller
    let count = (w / (74.0 * u)).ceil() as u32;
    let stands = |i: u32, row: u32| (i as f32 + 0.25 + 0.5 * hash(s + 300 + row * 50 + i)) / count as f32;
    let back = |k: f32| square(k) - h * 0.045;
    for i in 0..count {
        let k = stands(i, 1);
        let size = (30.0 + 12.0 * hash(s + 390 + i)) * u;
        if hash(s + 380 + i) > 0.25 {
            house(p, pos2(near.left() + near.width() * k, back(k) + 3.0 * u), size, size * 0.62, s + 520 + i * 7, t);
        }
    }
    hill(p, near, mix(shade, SNOW, 0.52), mix(shade, SNOW, 0.40), back);
    let tower = near.left() + near.width() * look.church;
    church(p, pos2(tower, square(look.church) + 3.0 * u), 150.0 * u, t);
    for i in 0..count {
        let k = stands(i, 0);
        let x = near.left() + near.width() * k;
        let size = (46.0 + 24.0 * hash(s + 340 + i)) * u;
        let by_church = x > tower - 48.0 * u && x < tower + 92.0 * u;
        if hash(s + 430 + i) > 0.22 && !by_church {
            house(p, pos2(x, square(k) + 3.0 * u), size, size * 0.66, s + 420 + i * 7, t);
        }
    }
    hill(p, near, mix(shade, SNOW, 0.74), mix(shade, SNOW, 0.36), square);
    // light from the windows on the snow
    for i in 0..count {
        let k = stands(i, 0);
        light(p, pos2(near.left() + near.width() * k, square(k) + 16.0 * u), 40.0 * u, with_alpha(WINDOW, 40));
    }

    let front = near.translate(vec2(-look.shift.x * 12.0, 0.0));
    let foot = pos2(front.left() + front.width() * look.tree, r.top() + h * 0.90);
    big_tree(p, foot, h * 0.66, t);
    let drift = |k: f32| r.top() + h * (0.895 + 0.030 * (k * 5.0 + hash(s + 6) * 6.0).sin());
    hill(p, front, SNOW, mix(shade, SNOW, 0.62), drift);
    light(p, foot + vec2(0.0, 6.0), h * 0.26, with_alpha(WINDOW, 60));
    // presents under the tree
    for (i, (x, k)) in [(-0.115f32, 0.9f32), (-0.045, 1.25), (0.060, 1.0), (0.125, 0.75)].iter().enumerate() {
        let size = h * 0.052 * k;
        let b = Rect::from_min_size(foot + vec2(x * h - size * 0.5, -size * 0.6), vec2(size * 1.15, size));
        let col = [theme::berry(), theme::gold(), theme::pine(), Color32::from_rgb(0x4f, 0x8f, 0xc8)][i];
        let tie = if i == 1 { theme::berry() } else { Color32::from_rgb(0xff, 0xf1, 0xd6) };
        p.rect_filled(b, 1.0, col);
        p.rect_filled(Rect::from_center_size(b.center(), vec2(size * 0.16, size)), 0.0, tie);
        for q in [-1.0f32, 1.0] {
            p.circle_filled(b.center_top() + vec2(q * size * 0.14, -size * 0.05), size * 0.12, tie);
        }
    }
    snowfall(p, r, t as f32 + s as f32, (90.0 * (w * h / 380_000.0).clamp(0.22, 1.0)) as u32, 0.9, None);
}

/// Where the bauble hangs.
#[derive(Clone, Copy, Debug)]
pub struct Bauble {
    pub centre: Pos2,
    pub radius: f32,
}

/// A glass ball in a colour, with its cap: the light on it comes from the top left.
pub fn ball(p: &Painter, c: Pos2, r: f32, col: Color32) {
    let n = (r * 0.55).clamp(14.0, 46.0) as usize;
    for k in 0..n {
        let u = k as f32 / n as f32;
        let shade = if u < 0.45 {
            mix(mix(col, Color32::BLACK, 0.55), col, u / 0.45)
        } else {
            mix(col, mix(col, Color32::WHITE, 0.34), (u - 0.45) / 0.55)
        };
        p.circle_filled(c + vec2(-0.27, -0.30) * r * u, r * (1.0 - 0.86 * u), shade);
    }
    // the rim takes a little of the snow's light from below
    let rim: Vec<Pos2> = (0..=14)
        .map(|k| (18.0 + 100.0 * k as f32 / 14.0f32).to_radians())
        .map(|a| c + vec2(a.cos(), a.sin()) * r * 0.93)
        .collect();
    p.add(Shape::line(rim, Stroke::new((r * 0.035).max(1.0), rgba(255, 255, 255, 46))));
}

/// The gold cap a ball hangs from.
pub fn cap(p: &Painter, c: Pos2, r: f32) {
    let (gold, deep) = (Color32::from_rgb(0xf3, 0xcb, 0x72), Color32::from_rgb(0xa8, 0x74, 0x2c));
    let b = Rect::from_center_size(c - vec2(0.0, r * 1.05), vec2(r * 0.44, r * 0.24));
    p.circle_stroke(b.center_top() - vec2(0.0, r * 0.08), r * 0.10, Stroke::new((r * 0.045).max(1.0), gold));
    p.rect_filled(b, (r * 0.05).round(), gold);
    p.rect_filled(Rect::from_min_max(pos2(b.center().x, b.top()), b.max), (r * 0.05).round(), mix(gold, deep, 0.45));
}

/// The bauble that is the Play button: it hangs on a ribbon from the picture's top and swings a little.
pub fn bauble(p: &Painter, r: Rect, x: f32, radius: f32, swell: f32, t: f64, on: bool) -> Bauble {
    let hook = pos2(r.left() + r.width() * x, r.top());
    let radius = radius * (1.0 + 0.06 * swell);
    let long = r.height() * 0.42;
    let a = 0.030 * (t * 0.9).sin() as f32 * (1.0 - 0.7 * swell);
    let c = hook + vec2(a.sin(), a.cos()) * long;
    let glow = if on { theme::berry() } else { Color32::from_rgb(0x70, 0x80, 0x84) };
    light(p, c, radius * 2.3, with_alpha(glow, (70.0 + 70.0 * swell) as u8));
    p.line_segment([hook - vec2(0.0, 2.0), c - vec2(0.0, radius * 1.2)], Stroke::new(3.0, theme::gold()));
    p.line_segment([hook - vec2(-0.8, 2.0), c - vec2(-0.8, radius * 1.2)], Stroke::new(1.0, rgba(120, 78, 24, 160)));
    ball(p, c, radius, glow);
    // a band of frost with stars above and below the sign
    for (y, bend) in [(-0.50f32, 0.10f32), (0.52, 0.16)] {
        let half = (1.0 - y * y).sqrt() * 0.985;
        let arc: Vec<Pos2> =
            (0..=20).map(|k| k as f32 / 10.0 - 1.0).map(|q| c + vec2(q * half, y + bend * (1.0 - q * q)) * radius).collect();
        p.add(Shape::line(arc, Stroke::new((radius * 0.045).max(1.4), rgba(255, 238, 205, 215))));
        for q in [-0.7f32, -0.35, 0.0, 0.35, 0.7] {
            let d = if y < 0.0 { -0.13 } else { 0.13 };
            p.circle_filled(
                c + vec2(q * half * 0.9, y + bend * (1.0 - q * q) + d) * radius,
                radius * 0.030,
                rgba(255, 238, 205, 200),
            );
        }
    }
    cap(p, c, radius);
    p.circle_filled(c + vec2(-0.42, -0.50) * radius, radius * 0.10, rgba(255, 255, 255, 150));
    p.circle_filled(c + vec2(-0.56, -0.30) * radius, radius * 0.045, rgba(255, 255, 255, 130));
    Bauble { centre: c, radius }
}

/// A snowman, `h` high, standing at `base`: he looks at the pointer.
pub fn snowman(p: &Painter, base: Pos2, h: f32, f: fx::Frame) {
    let deep = Color32::from_rgb(0xb4, 0xcd, 0xdd);
    let lean = if f.moving { (f.t * 1.1).sin() as f32 * h * 0.008 } else { 0.0 };
    let (low, top) = (base - vec2(0.0, h * 0.26), base + vec2(lean, -h * 0.63));
    let twig = Stroke::new((h * 0.022).max(1.2), Color32::from_rgb(0x6b, 0x49, 0x33));
    for side in [-1.0f32, 1.0] {
        let (a, b) = (low + vec2(side * h * 0.20, -h * 0.12), low + vec2(side * h * 0.40, -h * 0.30));
        p.line_segment([a, b], twig);
        p.line_segment([a + (b - a) * 0.7, b + vec2(side * h * 0.03, h * 0.06)], twig);
    }
    for (c, r) in [(low, h * 0.27), (top, h * 0.185)] {
        p.circle_filled(c, r, deep);
        p.circle_filled(c - vec2(r * 0.07, r * 0.08), r * 0.92, SNOW);
    }
    let coal = Color32::from_rgb(0x2a, 0x2f, 0x36);
    for k in 0..3 {
        p.circle_filled(low + vec2(0.0, h * (-0.06 + 0.085 * k as f32)), h * 0.018, coal);
    }
    let look = f.pointer.map(|at| (at - top).normalized() * h * 0.022).unwrap_or(vec2(h * 0.015, 0.0));
    for x in [-0.065f32, 0.065] {
        p.circle_filled(top + vec2(x * h, -h * 0.035) + look, h * 0.021, coal);
    }
    let nose = top + look * 0.8;
    p.add(Shape::convex_polygon(
        vec![nose + vec2(0.0, -h * 0.018), nose + vec2(h * 0.13, h * 0.022), nose + vec2(0.0, h * 0.030)],
        Color32::from_rgb(0xf0, 0x86, 0x38),
        Stroke::NONE,
    ));
    // scarf and hat
    let scarf = theme::berry();
    let neck = top + vec2(0.0, h * 0.155);
    p.rect_filled(
        Rect::from_min_max(neck + vec2(h * 0.05, 0.0), neck + vec2(h * 0.12, h * 0.20)),
        2.0,
        mix(scarf, Color32::BLACK, 0.22),
    );
    p.rect_filled(Rect::from_center_size(neck, vec2(h * 0.32, h * 0.075)), (h * 0.035).round(), scarf);
    let felt = Color32::from_rgb(0x22, 0x26, 0x2e);
    let brim = top - vec2(0.0, h * 0.135);
    p.rect_filled(Rect::from_min_max(brim + vec2(-h * 0.115, -h * 0.20), brim + vec2(h * 0.115, 0.0)), 2.0, felt);
    p.rect_filled(
        Rect::from_min_max(brim + vec2(-h * 0.115, -h * 0.065), brim + vec2(h * 0.115, -h * 0.015)),
        0.0,
        theme::gold(),
    );
    p.rect_filled(Rect::from_center_size(brim, vec2(h * 0.38, h * 0.035)), 1.0, felt);
}

/// A bow of ribbon about `c`.
fn bow(p: &Painter, c: Pos2, s: f32, col: Color32, wag: f32) {
    let dark = mix(col, Color32::BLACK, 0.28);
    for side in [-1.0f32, 1.0] {
        let turn = |v: Vec2| {
            let a = side * wag;
            c + vec2(v.x * a.cos() - v.y * a.sin(), v.x * a.sin() + v.y * a.cos()) * s
        };
        p.add(Shape::convex_polygon(
            vec![
                turn(vec2(0.0, 0.0)),
                turn(vec2(side * 0.36, 0.20)),
                turn(vec2(side * 0.72, 1.0)),
                turn(vec2(side * 0.46, 0.86)),
                turn(vec2(side * 0.24, 1.02)),
            ],
            dark,
            Stroke::NONE,
        ));
        let loops: Vec<Pos2> = (0..=16)
            .map(|k| k as f32 / 16.0 * std::f32::consts::TAU)
            .map(|a| {
                turn(vec2(
                    side * (0.55 - 0.55 * a.cos()),
                    -0.26 * (1.0 - a.cos()) * 0.6 + 0.36 * a.sin() * (0.35 + 0.65 * (0.5 - 0.5 * a.cos())),
                ))
            })
            .collect();
        p.add(Shape::convex_polygon(loops.clone(), col, Stroke::new(1.0, dark)));
        let hole: Vec<Pos2> = loops.iter().map(|q| c + (*q - c) * 0.52 + vec2(side * s * 0.36, -s * 0.10)).collect();
        p.add(Shape::convex_polygon(hole, dark, Stroke::NONE));
    }
    p.rect_filled(Rect::from_center_size(c, vec2(s * 0.34, s * 0.40)), (s * 0.12).round(), mix(col, Color32::WHITE, 0.16));
}

/// A present seen from the front, filling `r`: paper in one of a few patterns, a ribbon and a bow. What is not
/// built yet is still wrapped.
pub fn present(p: &Painter, r: Rect, seed: u32, near: f32, t: f64) {
    let cream = Color32::from_rgb(0xff, 0xf1, 0xd6);
    let papers = [
        (Color32::from_rgb(0xb8, 0x26, 0x34), cream),
        (Color32::from_rgb(0x1f, 0x6b, 0x4c), theme::gold()),
        (Color32::from_rgb(0xe9, 0xdc, 0xc0), Color32::from_rgb(0xc2, 0x2c, 0x38)),
        (Color32::from_rgb(0x2b, 0x5c, 0x86), cream),
        (Color32::from_rgb(0xc9, 0x93, 0x5c), Color32::from_rgb(0x1f, 0x6b, 0x4c)),
    ];
    let (paper, tie) = papers[seed as usize % papers.len()];
    p.rect_filled(r, 0.0, paper);
    let ink = mix(paper, if seed as usize % papers.len() == 2 { theme::berry() } else { Color32::WHITE }, 0.20);
    match seed % 4 {
        0 => {
            let mut x = r.left() - r.height();
            while x < r.right() {
                p.line_segment([pos2(x, r.bottom() + 6.0), pos2(x + r.height(), r.top() - 6.0)], Stroke::new(7.0, ink));
                x += 22.0;
            }
        }
        1 => {
            for (i, j) in (0..12).flat_map(|i| (0..8).map(move |j| (i, j))) {
                p.circle_filled(
                    pos2(r.left() + 8.0 + i as f32 * 18.0 + if j % 2 == 0 { 9.0 } else { 0.0 }, r.top() + 6.0 + j as f32 * 16.0),
                    2.8,
                    ink,
                );
            }
        }
        2 => {
            for (i, j) in (0..8).flat_map(|i| (0..6).map(move |j| (i, j))) {
                star(
                    p,
                    pos2(
                        r.left() + 12.0 + i as f32 * 28.0 + if j % 2 == 0 { 14.0 } else { 0.0 },
                        r.top() + 10.0 + j as f32 * 23.0,
                    ),
                    5.5,
                    ink,
                );
            }
        }
        _ => {
            for i in 0..12 {
                let x = r.left() + 7.0 + i as f32 * 20.0;
                p.line_segment(
                    [pos2(x, r.top()), pos2(x, r.bottom())],
                    Stroke::new(if i % 2 == 0 { 7.0 } else { 1.5 }, with_alpha(ink, 170)),
                );
                let y = r.top() + 7.0 + i as f32 * 20.0;
                p.line_segment(
                    [pos2(r.left(), y), pos2(r.right(), y)],
                    Stroke::new(if i % 2 == 0 { 7.0 } else { 1.5 }, with_alpha(ink, 170)),
                );
            }
        }
    }
    // the fold where the paper meets, then the ribbon
    let c = pos2(r.left() + r.width() * 0.44, r.top() + r.height() * 0.47);
    let wide = 13.0;
    let shade = rgba(0, 0, 0, 46);
    p.rect_filled(
        Rect::from_min_max(pos2(c.x - wide * 0.5 + 2.5, r.top()), pos2(c.x + wide * 0.5 + 2.5, r.bottom())),
        0.0,
        shade,
    );
    p.rect_filled(
        Rect::from_min_max(pos2(r.left(), c.y - wide * 0.5 + 2.5), pos2(r.right(), c.y + wide * 0.5 + 2.5)),
        0.0,
        shade,
    );
    for b in [
        Rect::from_min_max(pos2(r.left(), c.y - wide * 0.5), pos2(r.right(), c.y + wide * 0.5)),
        Rect::from_min_max(pos2(c.x - wide * 0.5, r.top()), pos2(c.x + wide * 0.5, r.bottom())),
    ] {
        p.rect_filled(b, 0.0, tie);
        p.rect_stroke(b, 0.0, Stroke::new(1.0, mix(tie, Color32::BLACK, 0.18)), StrokeKind::Inside);
    }
    bow(p, c, 26.0 * (1.0 + 0.14 * near), tie, near * 0.16 * (t * 9.0).sin() as f32);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_nights_until_christmas_are_counted() {
        let day = 86_400;
        // 22 December 2026, noon
        let at = 1_797_940_800;
        assert_eq!(crate::saves::stamp_of(at), "20261222-120000");
        assert_eq!(countdown(at), "3 nights until Christmas");
        assert_eq!(countdown(at + 2 * day), "It's Christmas Eve");
        assert_eq!(countdown(at + 3 * day), "Merry Christmas");
        assert_eq!(countdown(at + 9 * day), "Last night of the year");
        assert_eq!(countdown(at + 10 * day), "Happy New Year");
        assert_eq!(countdown(at + 40 * day), "Welcome back");
    }
}
