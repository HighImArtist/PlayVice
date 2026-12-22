//! What moves in the window: the ground behind the pages (a dusk sky with stars, embers that rise and give way to
//! the pointer, and a floor of light lines running towards you), the lit edges of the cards (brightest where the
//! pointer is, with a light that runs round the chosen one), the rings a click leaves, and the way a page's parts
//! come in one after the other.
//!
//! All of it is drawn from the time and the pointer alone, with no state kept between frames, so a design picture
//! at a fixed time shows exactly what the window shows. With motion off (Settings, About) the time stands still and
//! nothing asks for another frame.

use eframe::egui::{self, Color32, Painter, Pos2, Rect, Shape, Stroke, Vec2, epaint::Mesh, pos2, vec2};

use crate::theme::{self, hash, mix, rgba, with_alpha};

/// The frame's clock and pointer, set once by the window and read by whatever draws.
#[derive(Clone, Copy, Debug)]
pub struct Frame {
    /// Seconds; stands still with motion off.
    pub t: f64,
    pub pointer: Option<Pos2>,
    /// Whether anything moves at all.
    pub moving: bool,
}

fn key() -> egui::Id {
    egui::Id::unique("fx-frame")
}

pub fn set(ctx: &egui::Context, f: Frame) {
    ctx.data_mut(|d| d.insert_temp(key(), f));
}

pub fn get(ctx: &egui::Context) -> Frame {
    ctx.data(|d| d.get_temp(key())).unwrap_or(Frame { t: 0.0, pointer: None, moving: false })
}

/// From 0 to 1 and back, once every `period` seconds.
pub fn pulse(t: f64, period: f64) -> f32 {
    (0.5 - 0.5 * (t / period * std::f64::consts::TAU).cos()) as f32
}

fn ease_out(k: f32) -> f32 {
    1.0 - (1.0 - k.clamp(0.0, 1.0)).powi(3)
}

/// How far part `index` of something shown since `since` has come in, from 0 to 1: each part starts a little after
/// the one before it.
pub fn arrive(ctx: &egui::Context, since: f64, index: usize) -> f32 {
    let f = get(ctx);
    if !f.moving {
        return 1.0;
    }
    let k = ((f.t - since - 0.055 * index as f64) / 0.38).clamp(0.0, 1.0) as f32;
    if k < 1.0 {
        ctx.request_repaint();
    }
    ease_out(k)
}

/// A part of a page that comes in: it rises a little and clears up.
pub fn arriving<R>(ui: &mut egui::Ui, since: f64, index: usize, body: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let a = arrive(ui.ctx(), since, index);
    if a >= 1.0 {
        return body(ui);
    }
    ui.add_space((1.0 - a) * 16.0);
    ui.scope(|ui| {
        ui.set_opacity(a);
        body(ui)
    })
    .inner
}

/// The colour of the window's ground at a height (what a rounded corner is cut back to).
pub fn ground_at(r: Rect, y: f32) -> Color32 {
    let k = ((y - r.top()) / r.height().max(1.0)).clamp(0.0, 1.0);
    let (top, mid, low) = (Color32::from_rgb(0x1a, 0x0e, 0x3a), Color32::from_rgb(0x0f, 0x09, 0x26), Color32::from_rgb(0x08, 0x05, 0x12));
    if k < 0.55 { mix(top, mid, k / 0.55) } else { mix(mid, low, (k - 0.55) / 0.45) }
}

fn quad(m: &mut Mesh, r: Rect, top: Color32, bottom: Color32) {
    let i = m.vertices.len() as u32;
    m.colored_vertex(r.left_top(), top);
    m.colored_vertex(r.right_top(), top);
    m.colored_vertex(r.right_bottom(), bottom);
    m.colored_vertex(r.left_bottom(), bottom);
    m.add_triangle(i, i + 1, i + 2);
    m.add_triangle(i, i + 2, i + 3);
}

/// A round light that fades to nothing at its rim.
pub fn light(p: &Painter, c: Pos2, radius: f32, col: Color32) {
    let mut m = Mesh::default();
    m.colored_vertex(c, col);
    let n = 28u32;
    for k in 0..n {
        let a = k as f32 / n as f32 * std::f32::consts::TAU;
        m.colored_vertex(c + vec2(a.cos(), a.sin()) * radius, Color32::TRANSPARENT);
    }
    for k in 0..n {
        m.add_triangle(0, 1 + k, 1 + (k + 1) % n);
    }
    p.add(Shape::mesh(m));
}

/// The window's ground.
pub fn backdrop(p: &Painter, r: Rect, f: Frame) {
    let (w, h) = (r.width(), r.height());
    let t = f.t as f32;
    let mut m = Mesh::default();
    let mid = r.top() + h * 0.55;
    quad(&mut m, Rect::from_min_max(r.min, pos2(r.right(), mid)), ground_at(r, r.top()), ground_at(r, mid));
    quad(&mut m, Rect::from_min_max(pos2(r.left(), mid), r.max), ground_at(r, mid), ground_at(r, r.bottom()));
    // the afterglow of the sun that has gone down, low in the window
    quad(
        &mut m,
        Rect::from_min_max(pos2(r.left(), r.bottom() - h * 0.34), r.max),
        Color32::TRANSPARENT,
        with_alpha(theme::pink(), 30),
    );
    p.add(Shape::mesh(m));

    // stars, each with a beat of its own
    for i in 0..70u32 {
        let pos = pos2(r.left() + hash(i * 3 + 11) * w, r.top() + hash(i * 3 + 12).powf(1.5) * h * 0.62);
        let beat = 0.55 + 0.45 * ((t * (0.4 + 1.3 * hash(i * 3 + 13)) + hash(i + 400) * 6.3).sin());
        p.circle_filled(pos, 0.5 + hash(i * 7 + 5) * 0.9, rgba(235, 225, 255, (22.0 + 95.0 * hash(i * 5 + 2) * beat) as u8));
    }

    // the floor: lines of light that run towards the bottom of the window, and the ones that cross them
    let horizon = r.bottom() - h * 0.20;
    let floor = r.bottom() - horizon;
    let run = (t * 0.16).fract();
    for k in 0..9 {
        let z = (k as f32 + run) / 9.0;
        let y = horizon + floor * z.powf(2.4);
        p.line_segment(
            [pos2(r.left(), y), pos2(r.right(), y)],
            Stroke::new(1.0, with_alpha(theme::pink(), (4.0 + 34.0 * z) as u8)),
        );
    }
    let cx = r.center().x;
    for i in -12..=12 {
        let far = cx + i as f32 * w * 0.022;
        let near = cx + i as f32 * w * 0.085;
        let mut line = Mesh::default();
        let (a, b) = (
            with_alpha(theme::violet(), 0),
            with_alpha(theme::violet(), 34),
        );
        let j = line.vertices.len() as u32;
        line.colored_vertex(pos2(far - 0.5, horizon), a);
        line.colored_vertex(pos2(far + 0.5, horizon), a);
        line.colored_vertex(pos2(near + 0.8, r.bottom()), b);
        line.colored_vertex(pos2(near - 0.8, r.bottom()), b);
        line.add_triangle(j, j + 1, j + 2);
        line.add_triangle(j, j + 2, j + 3);
        p.add(Shape::mesh(line));
    }

    // the pointer's own light
    if let Some(at) = f.pointer.filter(|at| r.contains(*at)) {
        light(p, at, 230.0, with_alpha(theme::violet(), 26));
    }

    // embers that rise, sway, and step aside for the pointer
    let tints = [theme::pink(), theme::ORANGE, theme::accent(), theme::gold()];
    for i in 0..56u32 {
        let speed = 9.0 + 26.0 * hash(i * 9 + 1);
        let span = h + 60.0;
        let travelled = (hash(i * 9 + 2) * span + speed * t).rem_euclid(span);
        let frac = travelled / span;
        let mut pos = pos2(r.left() + hash(i * 9 + 3) * w + (t * (0.3 + 0.5 * hash(i * 9 + 4)) + hash(i * 9 + 5) * 6.3).sin() * (8.0 + 14.0 * hash(i * 9 + 6)), r.bottom() + 30.0 - travelled);
        if let Some(at) = f.pointer {
            let d = pos - at;
            let far = d.length();
            if far < 190.0 && far > 0.5 {
                pos += d / far * (1.0 - far / 190.0).powi(2) * 34.0;
            }
        }
        let big = i % 9 == 0;
        let size = if big { 2.4 + 1.2 * hash(i * 9 + 7) } else { 0.8 + 1.1 * hash(i * 9 + 7) };
        let alive = (frac * std::f32::consts::PI).sin().powf(0.6);
        let col = tints[(i % 4) as usize];
        if big {
            light(p, pos, size * 5.0, with_alpha(col, (46.0 * alive) as u8));
        }
        p.circle_filled(pos, size, with_alpha(col, ((70.0 + 120.0 * hash(i * 9 + 8)) * alive) as u8));
    }
}

/// The points of a rounded rectangle's edge, clockwise from its top left, each with the direction that points
/// into it.
fn outline(r: Rect, rad: f32) -> Vec<(Pos2, Vec2)> {
    let rad = rad.min(r.width() * 0.5).min(r.height() * 0.5).max(0.0);
    let mut v = Vec::with_capacity(96);
    let corners = [
        (pos2(r.left() + rad, r.top() + rad), 180.0f32),
        (pos2(r.right() - rad, r.top() + rad), 270.0),
        (pos2(r.right() - rad, r.bottom() - rad), 0.0),
        (pos2(r.left() + rad, r.bottom() - rad), 90.0),
    ];
    for (n, (c, start)) in corners.iter().enumerate() {
        for k in 0..=8 {
            let a = (start + 90.0 * k as f32 / 8.0).to_radians();
            let d = vec2(a.cos(), a.sin());
            v.push((*c + d * rad, -d));
        }
        // the straight run to the next corner, in steps short enough for a colour to run along it
        let from = v.last().unwrap().0;
        let next = corners[(n + 1) % 4];
        let a = next.1.to_radians();
        let to = next.0 + vec2(a.cos(), a.sin()) * rad;
        let inward = v.last().unwrap().1;
        let steps = ((to - from).length() / 26.0).ceil().max(1.0) as usize;
        for k in 1..steps {
            v.push((from + (to - from) * (k as f32 / steps as f32), inward));
        }
    }
    v
}

/// A card's ground: deep, a little lighter at its top left.
pub fn fill(p: &Painter, r: Rect, rad: f32, top_left: Color32, bottom_right: Color32) {
    let pts = outline(r, rad);
    let col = |q: Pos2| mix(top_left, bottom_right, ((q.x - r.left()) + (q.y - r.top())) / (r.width() + r.height()).max(1.0));
    let mut m = Mesh::default();
    m.colored_vertex(r.center(), col(r.center()));
    for (q, _) in &pts {
        m.colored_vertex(*q, col(*q));
    }
    let n = pts.len() as u32;
    for k in 0..n {
        m.add_triangle(0, 1 + k, 1 + (k + 1) % n);
    }
    p.add(Shape::mesh(m));
}

/// A card's edge: a hairline from the accent into pink, brighter with `lit` (0 to 1), brightest where the pointer
/// is near, and with `beam` a light that runs round it.
pub fn lit_edge(p: &Painter, r: Rect, rad: f32, f: Frame, lit: f32, beam: bool) {
    let pts = outline(r, rad);
    let n = pts.len();
    let mut along = Vec::with_capacity(n);
    let mut total = 0.0;
    for i in 0..n {
        along.push(total);
        total += (pts[(i + 1) % n].0 - pts[i].0).length();
    }
    let lit = lit.clamp(0.0, 1.0);
    let run = (f.t / 11.0).fract() as f32;
    let mut m = Mesh::default();
    let mut glow = Mesh::default();
    for (i, (q, inward)) in pts.iter().enumerate() {
        let diag = ((q.x - r.left()) + (q.y - r.top())) / (r.width() + r.height()).max(1.0);
        let mut col = with_alpha(
            mix(theme::accent(), theme::pink(), diag),
            (34.0 + 150.0 * lit) as u8,
        );
        let mut shine = 0.0f32;
        if let Some(at) = f.pointer {
            let k = (1.0 - (*q - at).length() / 300.0).max(0.0).powi(2);
            if k > 0.0 {
                col = mix(col, mix(theme::pink(), theme::accent(), k), k);
                shine = shine.max(k * 0.7);
            }
        }
        if beam && f.moving {
            let s = along[i] / total.max(1.0);
            let apart = (s - run).abs().min(1.0 - (s - run).abs());
            let k = (1.0 - apart / 0.075).max(0.0);
            if k > 0.0 {
                col = mix(col, theme::gold(), k);
                shine = shine.max(k);
            }
        }
        m.colored_vertex(*q, col);
        m.colored_vertex(*q + *inward * 1.6, col);
        glow.colored_vertex(*q, with_alpha(col, (90.0 * shine) as u8));
        glow.colored_vertex(*q - *inward * 9.0, Color32::TRANSPARENT);
    }
    for i in 0..n as u32 {
        let (a, b) = (i * 2, ((i + 1) % n as u32) * 2);
        for mesh in [&mut m, &mut glow] {
            mesh.add_triangle(a, a + 1, b);
            mesh.add_triangle(a + 1, b + 1, b);
        }
    }
    p.add(Shape::mesh(glow));
    p.add(Shape::mesh(m));
}

/// Cuts a drawn rectangle's corners back to the window's ground, so that it reads as rounded (`ground` is the
/// rectangle the ground was drawn in).
pub fn round_off(p: &Painter, r: Rect, rad: f32, ground: Rect) {
    let corners = [(r.left_top(), vec2(1.0, 1.0), 180.0f32), (r.right_top(), vec2(-1.0, 1.0), 270.0), (r.right_bottom(), vec2(-1.0, -1.0), 0.0), (r.left_bottom(), vec2(1.0, -1.0), 90.0)];
    for (corner, into, start) in corners {
        let c = corner + into * rad;
        let col = ground_at(ground, corner.y);
        let mut m = Mesh::default();
        m.colored_vertex(corner, col);
        for k in 0..=8 {
            let a = (start + 90.0 * k as f32 / 8.0).to_radians();
            m.colored_vertex(c + vec2(a.cos(), a.sin()) * rad, col);
        }
        for k in 1..=8 {
            m.add_triangle(0, k, k + 1);
        }
        p.add(Shape::mesh(m));
    }
}

/// The light a click leaves on what was clicked: it starts under the pointer and grows into the thing's own
/// shape (`rad` is its corner), so it never shows outside it.
pub fn ripple(ui: &egui::Ui, resp: &egui::Response, r: Rect, rad: f32, col: Color32) {
    let id = resp.id.with("ripple");
    let f = get(ui.ctx());
    if resp.clicked() {
        if let Some(pos) = resp.interact_pointer_pos() {
            ui.data_mut(|d| d.insert_temp(id, (f.t, pos)));
        }
    }
    if !f.moving {
        return;
    }
    if let Some((t0, pos)) = ui.data(|d| d.get_temp::<(f64, Pos2)>(id)) {
        let k = ((f.t - t0) / 0.5) as f32;
        if (0.0..1.0).contains(&k) {
            let e = ease_out(k);
            let from = pos.clamp(r.min, r.max);
            let shape = Rect::from_center_size(from + (r.center() - from) * e, r.size() * e);
            let corner = rad.min(shape.width() * 0.5).min(shape.height() * 0.5);
            ui.painter().with_clip_rect(r).rect_filled(shape, egui::CornerRadius::same(corner as u8), with_alpha(col, (60.0 * (1.0 - k)) as u8));
            ui.ctx().request_repaint();
        }
    }
}

/// A band of light, as bright as `alpha` in its middle, that crosses `r` from left to right as `k` goes from 0 to 1.
pub fn sweep(p: &Painter, r: Rect, k: f32, alpha: u8) {
    let wide = r.width() * 0.36;
    let x = r.left() - wide + (r.width() + wide * 2.0) * k;
    let lean = r.height() * 0.5;
    let p = p.with_clip_rect(r);
    let mut m = Mesh::default();
    let (clear, white) = (Color32::TRANSPARENT, rgba(255, 255, 255, alpha));
    for (x0, x1, a, b) in [(x - wide * 0.5, x, clear, white), (x, x + wide * 0.5, white, clear)] {
        let i = m.vertices.len() as u32;
        m.colored_vertex(pos2(x0 + lean, r.top()), a);
        m.colored_vertex(pos2(x1 + lean, r.top()), b);
        m.colored_vertex(pos2(x1 - lean, r.bottom()), b);
        m.colored_vertex(pos2(x0 - lean, r.bottom()), a);
        m.add_triangle(i, i + 1, i + 2);
        m.add_triangle(i, i + 2, i + 3);
    }
    p.add(Shape::mesh(m));
}

/// A rectangle grown or shrunk about its middle.
pub fn scaled(r: Rect, s: f32) -> Rect {
    Rect::from_center_size(r.center(), r.size() * s)
}
