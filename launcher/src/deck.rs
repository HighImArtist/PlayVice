//! The pictures of the window: a tape deck. The build you picked is the cassette in it, its reels turn while the game
//! runs, and a needle shows the frame rate. All of it is drawn here, from plain shapes and from the time alone, so a
//! design picture at a fixed time shows exactly what the window shows. Nothing of the game's own art is in it.

use eframe::egui::{
    Align2, Color32, CornerRadius, Painter, Pos2, Rect, Shape, Stroke, StrokeKind, Vec2, epaint::Mesh, pos2, vec2,
};

use crate::fx;
use crate::theme::{self, mix, rgba, with_alpha};

/// The paper of a cassette's label, and the ink on it.
const PAPER: Color32 = Color32::from_rgb(0xf3, 0xea, 0xd6);
const PEN: Color32 = Color32::from_rgb(0x24, 0x20, 0x2c);
const SHELL: Color32 = Color32::from_rgb(0x2b, 0x2a, 0x2c);

/// The colours of the labels' stripes.
const STRIPES: [Color32; 7] = [
    Color32::from_rgb(0xe4, 0x57, 0x2e),
    Color32::from_rgb(0x2b, 0x6c, 0xa3),
    Color32::from_rgb(0x2f, 0x8f, 0x83),
    Color32::from_rgb(0xe0, 0xa1, 0x2b),
    Color32::from_rgb(0x7a, 0x8b, 0x3a),
    Color32::from_rgb(0xa8, 0x3f, 0x4f),
    Color32::from_rgb(0x6b, 0x5b, 0x95),
];

/// The stripe a build's cassette has: always the same one for a build.
pub fn stripe(id: &str) -> Color32 {
    let at = if id.starts_with("cnf-vodkac") {
        0
    } else if id.starts_with("cnf-suspect") {
        1
    } else if id == "pengvin" || id == "wingvin" {
        2
    } else if id.starts_with("leila") || id.starts_with("own-leila") {
        3
    } else if id.starts_with("cnf-vodka092") {
        6
    } else if id.starts_with("cnf-vodka") {
        5
    } else if id.starts_with("cnf-") || id.starts_with("own-larp") {
        4
    } else {
        id.bytes().fold(7usize, |a, b| a.wrapping_mul(31).wrapping_add(b as usize)) % STRIPES.len()
    };
    STRIPES[at]
}

/// What stands behind the pages: the cabinet, with the rings of a large reel, faint, in a corner.
pub fn backdrop(p: &Painter, r: Rect, f: fx::Frame) {
    fx::ground(p, r);
    let c = pos2(r.right() - 70.0, r.bottom() - 30.0);
    let ring = with_alpha(theme::accent(), 7);
    for k in 1..9 {
        p.circle_stroke(c, 60.0 + 46.0 * k as f32, Stroke::new(if k % 3 == 0 { 9.0 } else { 1.5 }, ring));
    }
    for k in 0..3 {
        let a = f.t as f32 * 0.02 + k as f32 * std::f32::consts::TAU / 3.0;
        let d = vec2(a.cos(), a.sin());
        p.line_segment([c + d * 60.0, c + d * 330.0], Stroke::new(16.0, with_alpha(theme::accent(), 5)));
    }
}

/// The deck's metal front: lit from above, brushed, with a screw in each corner.
pub fn plate(p: &Painter, r: Rect, rad: f32) {
    let (a, b) = (theme::set().plate_a, theme::set().plate_b);
    // its shadow on the cabinet
    for k in 1..5 {
        let g = k as f32 * 2.5;
        p.rect_filled(r.translate(vec2(0.0, 5.0)).expand(g - 2.0), CornerRadius::same((rad + g) as u8), rgba(0, 0, 0, 22));
    }
    fx::fill(p, r, rad, a, b);
    let inner = p.with_clip_rect(r.shrink2(vec2(2.0, rad * 0.5)).intersect(p.clip_rect()));
    let mut y = r.top() + rad * 0.5;
    let mut i = 0;
    while y < r.bottom() - rad * 0.5 {
        let k = theme::hash(i);
        let col = if k > 0.5 { rgba(255, 255, 255, (22.0 * k) as u8) } else { rgba(0, 0, 0, (18.0 * (1.0 - k)) as u8) };
        inner.hline(r.x_range().shrink(3.0), y, Stroke::new(1.0, col));
        y += 2.0 + 2.0 * theme::hash(i + 900);
        i += 1;
    }
    p.rect_stroke(r, CornerRadius::same(rad as u8), Stroke::new(1.0, rgba(0, 0, 0, 120)), StrokeKind::Outside);
    p.rect_stroke(r, CornerRadius::same(rad as u8), Stroke::new(1.0, rgba(255, 255, 255, 70)), StrokeKind::Inside);
    for (k, c) in [r.left_top(), r.right_top(), r.right_bottom(), r.left_bottom()].into_iter().enumerate() {
        let into = (r.center() - c) / (r.size() * 0.5).max(Vec2::splat(1.0));
        screw(p, c + vec2(into.x.signum(), into.y.signum()) * 14.0, 4.5, 0.6 + 1.1 * k as f32);
    }
}

fn screw(p: &Painter, c: Pos2, r: f32, turn: f32) {
    p.circle_filled(c + vec2(0.0, 1.0), r, rgba(0, 0, 0, 90));
    p.circle_filled(c, r, mix(theme::set().plate_b, Color32::WHITE, 0.25));
    let d = vec2(turn.cos(), turn.sin()) * r * 0.72;
    p.line_segment([c - d, c + d], Stroke::new(1.4, rgba(0, 0, 0, 140)));
}

/// A place sunk into the front (the cassette's bay, the meter).
pub fn bay(p: &Painter, r: Rect, rad: f32) {
    let well = mix(theme::well(), Color32::BLACK, 0.35);
    p.rect_filled(r, CornerRadius::same(rad as u8), well);
    p.rect_stroke(r, CornerRadius::same(rad as u8), Stroke::new(2.0, rgba(0, 0, 0, 120)), StrokeKind::Inside);
    p.rect_stroke(
        r.expand(1.0),
        CornerRadius::same(rad as u8 + 1),
        Stroke::new(1.0, rgba(255, 255, 255, 60)),
        StrokeKind::Outside,
    );
}

/// What a cassette shows.
pub struct Tape<'a> {
    pub name: &'a str,
    /// The smaller line under the name: the version.
    pub version: &'a str,
    /// The console it is set to, as the side of the tape: "S" or "X"; empty for a build that has no sides.
    pub side: &'a str,
    pub stripe: Color32,
    /// How far the reels have turned, in radians.
    pub turn: f32,
    /// How much of the tape is on the right reel (0 to 1).
    pub wound: f32,
    /// On this PC. One that is not is still in its wrapper.
    pub here: bool,
}

/// A cassette as large as fits `r` (its shape is 1.58 wide to 1 high), in the middle of it. Gives its place.
pub fn cassette(p: &Painter, r: Rect, t: &Tape, f: fx::Frame) -> Rect {
    let w = r.width().min(r.height() * 1.58);
    let c = Rect::from_center_size(r.center(), vec2(w, w / 1.58));
    let u = w / 100.0;
    let at = |x: f32, y: f32| pos2(c.left() + x * u, c.top() + y * u);
    let part = |x0: f32, y0: f32, x1: f32, y1: f32| Rect::from_min_max(at(x0, y0), at(x1, y1));
    let round = |k: f32| CornerRadius::same((k * u).clamp(1.0, 250.0) as u8);
    // the shell, lit at its upper edge
    p.rect_filled(c.translate(vec2(0.0, 1.6 * u)), round(3.4), rgba(0, 0, 0, 110));
    p.rect_filled(c, round(3.4), SHELL);
    p.rect_stroke(c, round(3.4), Stroke::new((0.5 * u).max(1.0), rgba(255, 255, 255, 34)), StrokeKind::Inside);
    for (x, y) in [(4.0, 4.0), (96.0, 4.0), (4.0, 59.3), (96.0, 59.3)] {
        p.circle_filled(at(x, y), 1.3 * u, rgba(0, 0, 0, 150));
        p.circle_stroke(at(x, y), 1.3 * u, Stroke::new(0.8, rgba(255, 255, 255, 40)));
    }
    // the label: paper with three stripes
    let label = part(7.5, 5.5, 92.5, 47.0);
    p.rect_filled(label, round(1.8), PAPER);
    for (k, (y, high)) in [(25.5f32, 8.0f32), (34.2, 5.0), (39.9, 3.0)].into_iter().enumerate() {
        p.rect_filled(part(7.5, y, 92.5, y + high), CornerRadius::ZERO, mix(t.stripe, PAPER, 0.24 * k as f32));
    }
    // the side it is on, in a ring at the left
    let mut left = 11.0;
    if !t.side.is_empty() {
        p.circle_filled(at(15.0, 13.5), 4.6 * u, t.stripe);
        p.text(at(15.0, 13.7), Align2::CENTER_CENTER, t.side, theme::display(7.4 * u), PAPER);
        left = 22.5;
    }
    // the name, written by hand, over two ruled lines
    for y in [19.6, 23.6] {
        p.hline(at(left, y).x..=at(89.0, y).x, at(0.0, y).y, Stroke::new((0.25 * u).max(0.6), rgba(60, 50, 90, 60)));
    }
    let wide = (89.0 - left) * u;
    let mut size = 15.0 * u;
    let long = p.layout_no_wrap(t.name.to_string(), theme::hand(size), PEN).size().x;
    if long > wide {
        size *= wide / long;
    }
    let g = theme::elided(p, t.name, theme::hand(size), PEN, wide + 2.0);
    p.galley(pos2(at(left, 0.0).x, at(0.0, 19.4).y - g.size().y * 0.80), g, PEN);
    if !t.version.is_empty() && w > 220.0 {
        p.text(at(89.0, 23.0), Align2::RIGHT_BOTTOM, t.version, theme::strong((3.9 * u).max(9.0)), with_alpha(PEN, 190));
    }
    // the window, with the two reels behind it
    let pane = part(23.0, 27.5, 77.0, 43.5);
    p.rect_filled(pane, round(2.4), Color32::from_rgb(0x17, 0x15, 0x17));
    let seen = p.with_clip_rect(pane.shrink(0.6 * u).intersect(p.clip_rect()));
    let (a, b) = (at(33.0, 35.5), at(67.0, 35.5));
    let on = t.wound.clamp(0.0, 1.0);
    for (at, k) in [(a, 1.0 - on), (b, on)] {
        seen.circle_filled(at, (7.0 + 11.5 * k) * u, Color32::from_rgb(0x4a, 0x31, 0x28));
        seen.circle_stroke(at, (5.8 + 10.0 * k) * u, Stroke::new((0.3 * u).max(0.5), rgba(255, 255, 255, 16)));
    }
    seen.rect_filled(part(45.0, 29.5, 55.0, 41.5), round(0.8), rgba(255, 255, 255, 16));
    for k in 0..5 {
        seen.vline(
            at(46.5 + 1.75 * k as f32, 0.0).x,
            at(0.0, 38.0).y..=at(0.0, 41.0).y,
            Stroke::new(0.8, rgba(255, 255, 255, 70)),
        );
    }
    for at in [a, b] {
        hub(p, at, 5.6 * u, t.turn);
    }
    // the thick edge at its foot, with the holes
    let foot = vec![at(19.0, 63.3), at(22.5, 51.0), at(77.5, 51.0), at(81.0, 63.3)];
    p.add(Shape::convex_polygon(foot, mix(SHELL, Color32::WHITE, 0.07), Stroke::new(1.0, rgba(0, 0, 0, 120))));
    for (x, r) in [(30.0, 1.9), (40.0, 1.3), (60.0, 1.3), (70.0, 1.9)] {
        p.circle_filled(at(x, 57.8), r * u, Color32::from_rgb(0x0d, 0x0c, 0x0d));
    }
    if !t.here {
        wrapper(p, c, 3.4 * u, f);
    }
    c
}

/// A reel's hub: a ring with six teeth.
fn hub(p: &Painter, c: Pos2, r: f32, turn: f32) {
    p.circle_filled(c, r, Color32::from_rgb(0xe9, 0xe2, 0xd3));
    p.circle_filled(c, r * 0.62, Color32::from_rgb(0x12, 0x11, 0x12));
    for k in 0..6 {
        let a = turn + k as f32 * std::f32::consts::TAU / 6.0;
        let d = vec2(a.cos(), a.sin());
        p.line_segment(
            [c + d * r * 0.34, c + d * r * 0.70],
            Stroke::new((r * 0.17).max(1.0), Color32::from_rgb(0xe9, 0xe2, 0xd3)),
        );
    }
}

/// The clear wrapper of a cassette that was never played: a veil, slanted lights, and its tear strip.
fn wrapper(p: &Painter, c: Rect, rad: f32, f: fx::Frame) {
    let corner = CornerRadius::same(rad as u8);
    p.rect_filled(c, corner, rgba(214, 226, 236, 46));
    let clip = p.with_clip_rect(c.intersect(p.clip_rect()));
    let drift = if f.moving { (f.t * 0.25).sin() as f32 * 0.02 } else { 0.0 };
    for (x, wide, alpha) in [(0.10, 0.09, 44), (0.24, 0.03, 36), (0.68, 0.14, 34)] {
        let x0 = c.left() + (x + drift) * c.width();
        let lean = c.height() * 0.42;
        clip.add(Shape::convex_polygon(
            vec![
                pos2(x0 + lean, c.top()),
                pos2(x0 + lean + wide * c.width(), c.top()),
                pos2(x0 + wide * c.width(), c.bottom()),
                pos2(x0, c.bottom()),
            ],
            rgba(255, 255, 255, alpha),
            Stroke::NONE,
        ));
    }
    let y = c.top() + c.height() * 0.80;
    clip.rect_filled(
        Rect::from_min_max(pos2(c.left(), y), pos2(c.right(), y + c.height() * 0.045)),
        0.0,
        with_alpha(theme::gold(), 190),
    );
    p.rect_stroke(c, corner, Stroke::new(1.0, rgba(255, 255, 255, 90)), StrokeKind::Inside);
}

/// The needle meter: frames a second from 0 to `top`. `value`: where the needle stands, None at rest; `lit`: the lamp
/// behind the dial is on.
pub fn needle(p: &Painter, r: Rect, value: Option<f32>, top: f32, lit: bool, f: fx::Frame) {
    bay(p, r, 10.0);
    let face = r.shrink(6.0);
    let glow =
        if lit { mix(Color32::from_rgb(0xff, 0xe9, 0xbd), theme::gold(), 0.20) } else { Color32::from_rgb(0xc9, 0xbf, 0xa8) };
    p.rect_filled(face, CornerRadius::same(6), glow);
    let clip = p.with_clip_rect(face.intersect(p.clip_rect()));
    if lit {
        fx::light(&clip, pos2(face.center().x, face.bottom()), face.width() * 0.62, rgba(255, 252, 236, 150));
    }
    let ink = Color32::from_rgb(0x2a, 0x24, 0x20);
    let red = Color32::from_rgb(0xc2, 0x36, 0x22);
    // the needle turns about a point under the dial, over a sweep of 96 degrees
    let radius = (face.height() * 1.10).min(face.width() * 0.60);
    let c = pos2(face.center().x, face.top() + face.height() * 0.32 + radius);
    let dir = |k: f32| {
        let a = (-138.0 + 96.0 * k.clamp(-0.02, 1.03)).to_radians();
        vec2(a.cos(), a.sin())
    };
    let arc = |from: f32, to: f32, col: Color32, wide: f32| {
        let pts: Vec<Pos2> = (0..=24).map(|i| c + dir(from + (to - from) * i as f32 / 24.0) * radius).collect();
        clip.add(Shape::line(pts, Stroke::new(wide, col)));
    };
    // below thirty frames a second the scale is red
    let slow = (30.0 / top).min(1.0);
    arc(0.0, slow, red, 3.0);
    arc(slow, 1.0, ink, 1.6);
    let step = if top > 150.0 { 40.0 } else { 20.0 };
    let mut v = 0.0;
    while v <= top + 0.1 {
        let (d, col) = (dir(v / top), if v < 30.0 { red } else { ink });
        clip.line_segment([c + d * radius, c + d * (radius + 7.0)], Stroke::new(1.6, col));
        clip.text(c + d * (radius + 15.0), Align2::CENTER_CENTER, format!("{v:.0}"), theme::display(13.0), col);
        if v + step * 0.5 < top {
            let d = dir((v + step * 0.5) / top);
            clip.line_segment([c + d * radius, c + d * (radius + 4.0)], Stroke::new(1.0, ink));
        }
        v += step;
    }
    clip.text(
        pos2(face.center().x, face.bottom() - 11.0),
        Align2::CENTER_CENTER,
        "FRAMES A SECOND",
        theme::display(11.0),
        with_alpha(ink, 190),
    );
    // a needle that lives trembles a little
    let k = match value {
        Some(v) => v / top + if f.moving { 0.006 * (f.t * 9.0).sin() as f32 } else { 0.0 },
        None => -0.02,
    };
    let tip = c + dir(k) * (radius + 3.0);
    clip.line_segment([c + vec2(2.0, 2.0), tip + vec2(2.0, 2.0)], Stroke::new(1.6, rgba(0, 0, 0, 50)));
    clip.line_segment([c, tip], Stroke::new(1.8, Color32::from_rgb(0x1c, 0x18, 0x16)));
    // the glass: a light across its upper left
    let mut m = Mesh::default();
    for (q, a) in [
        (face.left_top(), 70u8),
        (pos2(face.left() + face.width() * 0.55, face.top()), 30),
        (pos2(face.left() + face.width() * 0.25, face.bottom()), 0),
        (face.left_bottom(), 20),
    ] {
        m.colored_vertex(q, rgba(255, 255, 255, a));
    }
    m.add_triangle(0, 1, 2);
    m.add_triangle(0, 2, 3);
    clip.add(Shape::mesh(m));
}

/// The short name on a label and its version: "Vodka Continued 1.1.5, Series S" is "Vodka Continued" and "1.1.5".
pub fn names(label: &str) -> (&str, &str) {
    let name = label.split(", Series").next().unwrap_or(label).split(" (experimental)").next().unwrap_or(label);
    match name.char_indices().find(|(i, c)| c.is_ascii_digit() && *i > 0 && name[..*i].ends_with(' ')) {
        Some((i, _)) => (name[..i].trim_end(), &name[i..]),
        None => (name, ""),
    }
}

/// The name for a small tape, which has no line for the version: with the version where two tapes have the same name.
pub fn told_apart<'a>(label: &'a str, others: &[&str]) -> &'a str {
    let (name, version) = names(label);
    match others.iter().any(|o| names(o).0 == name && names(o).1 != version) {
        true => &label[..name.len() + 1 + version.len()],
        false => name,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_label_has_a_name_and_a_version() {
        assert_eq!(names("Vodka Continued 1.1.5, Series S"), ("Vodka Continued", "1.1.5"));
        assert_eq!(names("LarpCity 1.3.1 RC4, Series X"), ("LarpCity", "1.3.1 RC4"));
        assert_eq!(names("WingVIn 0.1.22"), ("WingVIn", "0.1.22"));
        assert_eq!(names("their-fork2"), ("their-fork2", ""));
        // two Vodkas on the shelf say which one they are
        let shelf = ["Vodka 0.9.2, Series S", "Vodka 0.9.0, Series X", "LarpCity 1.4.3, Series S"];
        assert_eq!(shelf.map(|l| told_apart(l, &shelf)), ["Vodka 0.9.2", "Vodka 0.9.0", "LarpCity"]);
    }

    #[test]
    fn each_build_keeps_its_own_stripe() {
        assert_ne!(stripe("cnf-vodkac-s"), stripe("cnf-vodka-s"));
        assert_ne!(stripe("cnf-vodka092-s"), stripe("cnf-vodka-s"));
        assert_eq!(stripe("cnf-suspect-s"), stripe("cnf-suspect-x"));
        assert_eq!(stripe("some-fork"), stripe("some-fork"));
    }
}
