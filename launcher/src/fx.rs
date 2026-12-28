//! What moves in the window: the edges of the cards (brightest where the pointer is), the rings a click leaves, and
//! the way a page's parts come in one after the other. The winter night behind the pages is winter.rs.
//!
//! All of it is drawn from the time and the pointer alone, with no state kept between frames, so a design picture
//! at a fixed time shows exactly what the window shows. With motion off (Settings, About) the time stands still and
//! nothing asks for another frame.

use eframe::egui::{self, Color32, Painter, Pos2, Rect, Shape, Vec2, epaint::Mesh, pos2, vec2};

use crate::theme::{self, mix, rgba, with_alpha};
use crate::winter;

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
    let [top, mid, low] = theme::set().sky;
    if k < 0.55 { mix(top, mid, k / 0.55) } else { mix(mid, low, (k - 0.55) / 0.45) }
}

/// A rectangle with a colour running from its top to its bottom.
pub fn quad(m: &mut Mesh, r: Rect, top: Color32, bottom: Color32) {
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

/// The night the window's pages stand on.
pub fn ground(p: &Painter, r: Rect) {
    let mid = r.top() + r.height() * 0.55;
    let mut m = Mesh::default();
    quad(&mut m, Rect::from_min_max(r.min, pos2(r.right(), mid)), ground_at(r, r.top()), ground_at(r, mid));
    quad(&mut m, Rect::from_min_max(pos2(r.left(), mid), r.max), ground_at(r, mid), ground_at(r, r.bottom()));
    p.add(Shape::mesh(m));
}

/// The points of a rounded rectangle's edge, clockwise from its top left, each with the direction that points
/// into it.
pub fn outline(r: Rect, rad: f32) -> Vec<(Pos2, Vec2)> {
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

/// A card's edge: a hairline, brighter with `lit` (0 to 1) and where the pointer is near; with `beam` fairy lights
/// hang round it.
pub fn lit_edge(p: &Painter, r: Rect, rad: f32, f: Frame, lit: f32, beam: bool) {
    if beam {
        winter::lights_round(p, r, rad, f.t);
        return;
    }
    let pts = outline(r, rad);
    let n = pts.len() as u32;
    let quiet = with_alpha(theme::INK, (22.0 + 90.0 * lit.clamp(0.0, 1.0)) as u8);
    let mut m = Mesh::default();
    for (q, inward) in &pts {
        let near = f.pointer.map_or(0.0, |at| (1.0 - (*q - at).length() / 260.0).max(0.0).powi(2));
        let col = mix(quiet, with_alpha(theme::gold(), 200), near * 0.8);
        m.colored_vertex(*q, col);
        m.colored_vertex(*q + *inward * 1.3, col);
    }
    for i in 0..n {
        let (a, b) = (i * 2, ((i + 1) % n) * 2);
        m.add_triangle(a, a + 1, b);
        m.add_triangle(a + 1, b + 1, b);
    }
    p.add(Shape::mesh(m));
}

/// Cuts a drawn rectangle's corners back to the window's ground, so that it reads as rounded (`ground` is the
/// rectangle the ground was drawn in).
pub fn round_off(p: &Painter, r: Rect, rad: f32, ground: Rect) {
    let corners = [
        (r.left_top(), vec2(1.0, 1.0), 180.0f32),
        (r.right_top(), vec2(-1.0, 1.0), 270.0),
        (r.right_bottom(), vec2(-1.0, -1.0), 0.0),
        (r.left_bottom(), vec2(1.0, -1.0), 90.0),
    ];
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
    if resp.clicked()
        && let Some(pos) = resp.interact_pointer_pos()
    {
        ui.data_mut(|d| d.insert_temp(id, (f.t, pos)));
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
            ui.painter().with_clip_rect(r).rect_filled(
                shape,
                egui::CornerRadius::same(corner as u8),
                with_alpha(col, (60.0 * (1.0 - k)) as u8),
            );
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
