//! Fits the 800 x 600 playfield into the window, and draws text and shapes in
//! playfield units.
use crate::config::{H, W};
use macroquad::{miniquad::window::dpi_scale, prelude::*};
use std::f32::consts::TAU;

pub struct Fonts { pub medium: Font, pub bold: Font }

impl Fonts {
    pub fn load() -> Fonts {
        let font = |bytes: &[u8]| load_ttf_font_from_bytes(bytes).expect("bundled font");
        Fonts {
            medium: font(include_bytes!("../assets/Fredoka-500.ttf")),
            bold: font(include_bytes!("../assets/Fredoka-700.ttf")),
        }
    }
}

#[derive(Clone, Copy)]
pub struct View { pub scale: f32, left: f32, top: f32 }

impl View {
    pub fn current() -> View {
        let (w, h) = (W as f32, H as f32);
        let scale = (screen_width() / w).min(screen_height() / h).max(0.01);
        View { scale, left: (screen_width() - w * scale) / 2.0, top: (screen_height() - h * scale) / 2.0 }
    }

    /// Window position to playfield position.
    pub fn to_world(self, x: f32, y: f32) -> Vec2 {
        vec2((x - self.left) / self.scale, (y - self.top) / self.scale)
    }

    pub fn apply(self, shake: Vec2) {
        let (w, h) = (W as f32, H as f32);
        let px = |v: f32| (v * dpi_scale()).round() as i32;
        let mut camera = Camera2D::from_display_rect(Rect::new(-shake.x, -shake.y, w, h));
        camera.zoom.y = -camera.zoom.y; // y grows downwards
        camera.viewport = Some((px(self.left), px(self.top), px(w * self.scale), px(h * self.scale)));
        seal();
        set_camera(&camera);
    }

    /// Glyphs are rasterized at their size on screen, so text stays sharp at any scale.
    fn font_size(self, size: f32) -> (u16, f32) {
        let px = (size * self.scale).round().max(1.0);
        (px as u16, size / px)
    }

    pub fn text_width(self, text: &str, font: &Font, size: f32) -> f32 {
        let (px, scale) = self.font_size(size);
        measure_text(text, Some(font), px, scale).width
    }

    /// `align`: 0 puts the left edge at x, 0.5 the middle, 1 the right edge. y is the baseline.
    pub fn text(self, text: &str, x: f32, y: f32, align: f32, font: &Font, size: f32, color: Color) {
        let (font_size, font_scale) = self.font_size(size);
        let x = x - self.text_width(text, font, size) * align;
        draw_text_ex(text, x, y, TextParams { font: Some(font), font_size, font_scale, color, ..Default::default() });
    }
}

/// Ends a batch of drawing with an invisible plain shape.
///
/// Works around a miniquad 0.4.11 bug on desktop: when a font's glyph texture
/// outgrows itself while it is the last texture that was bound, its replacement
/// reuses the same OpenGL id, is taken to be bound already and stays empty, so
/// text turns into black blocks. With this, the last texture is never a font's.
pub fn seal() {
    draw_rectangle(0.0, 0.0, 1.0, 1.0, Color::new(0.0, 0.0, 0.0, 0.0));
}

pub fn rgb(hex: u32) -> Color {
    Color::from_hex(hex)
}

pub fn fade(c: Color, a: f32) -> Color {
    Color { a, ..c }
}

pub fn hsl(hue: f32, s: f32, l: f32) -> Color {
    let f = |n: f32| {
        let k = (n + hue / 30.0) % 12.0;
        l - s * l.min(1.0 - l) * (k - 3.0).min(9.0 - k).clamp(-1.0, 1.0)
    };
    Color::new(f(0.0), f(8.0), f(4.0), 1.0)
}

fn mesh(points: Vec<(Vec2, Color)>, indices: Vec<u16>) {
    let vertices = points.into_iter().map(|(p, c)| Vertex::new(p.x, p.y, 0.0, 0.0, 0.0, c)).collect();
    draw_mesh(&Mesh { vertices, indices, texture: None });
}

/// A band of quads; each item is one cross-section (edge, edge, color).
pub fn strip(sections: impl Iterator<Item = (Vec2, Vec2, Color)>) {
    let points: Vec<_> = sections.flat_map(|(a, b, c)| [(a, c), (b, c)]).collect();
    let indices = (0..(points.len() as u16 / 2).saturating_sub(1))
        .flat_map(|i| [0, 1, 2, 1, 3, 2].map(|k| i * 2 + k))
        .collect();
    mesh(points, indices);
}

/// A line that fades from one color to another.
pub fn gradient_line(a: Vec2, b: Vec2, width: f32, from: Color, to: Color) {
    let side = (b - a).normalize_or_zero().perp() * (width / 2.0);
    strip([(a - side, a + side, from), (b - side, b + side, to)].into_iter());
}

/// A disc colored from the center outwards; the stops are (distance from 0 to 1, color).
pub fn glow(x: f32, y: f32, r: f32, center: Color, stops: &[(f32, Color)]) {
    const SIDES: u16 = 48;
    let rings = stops.len() as u16;
    let mut points = vec![(vec2(x, y), center)];
    for i in 0..SIDES {
        let dir = Vec2::from_angle(i as f32 / SIDES as f32 * std::f32::consts::TAU);
        points.extend(stops.iter().map(|&(t, c)| (vec2(x, y) + dir * r * t, c)));
    }
    let mut indices = vec![];
    for i in 0..SIDES {
        let (a, b) = (1 + i * rings, 1 + (i + 1) % SIDES * rings);
        indices.extend([0, a, b]);
        for k in 0..rings - 1 { indices.extend([a + k, a + k + 1, b + k, b + k, a + k + 1, b + k + 1]); }
    }
    mesh(points, indices);
}

pub fn disc(x: f32, y: f32, r: f32, color: Color) {
    draw_poly(x, y, if r < 3.0 { 10 } else if r < 12.0 { 24 } else { 48 }, r, 0.0, color);
}

/// Four corners in order.
pub fn quad(p: [(f32, f32); 4], color: Color) {
    let [a, b, c, d] = p.map(|(x, y)| vec2(x, y));
    draw_triangle(a, b, c, color);
    draw_triangle(a, c, d, color);
}

/// Fills an outline that can be seen whole from `center`. Nothing overlaps, so
/// it also works with see-through colors.
pub fn blob(center: Vec2, outline: impl Iterator<Item = Vec2>, color: Color) {
    let mut points = vec![(center, color)];
    points.extend(outline.map(|p| (p, color)));
    let n = points.len() as u16 - 1;
    mesh(points, (0..n).flat_map(|i| [0, 1 + i, 1 + (i + 1) % n]).collect());
}

/// Points along an arc, from one angle to another.
pub fn arc(x: f32, y: f32, rx: f32, ry: f32, from: f32, to: f32, steps: u32) -> impl Iterator<Item = Vec2> {
    (0..=steps).map(move |i| {
        let a = from + (to - from) * i as f32 / steps as f32;
        vec2(x + a.cos() * rx, y + a.sin() * ry)
    })
}

pub fn ellipse(x: f32, y: f32, rx: f32, ry: f32, color: Color) {
    blob(vec2(x, y), arc(x, y, rx, ry, 0.0, TAU, 32), color);
}

/// A line through the points, with round joints and ends. Needs a solid color.
pub fn stroke(points: impl IntoIterator<Item = Vec2>, width: f32, color: Color) {
    let mut last: Option<Vec2> = None;
    for p in points {
        if let Some(l) = last { draw_line(l.x, l.y, p.x, p.y, width, color); }
        disc(p.x, p.y, width / 2.0, color);
        last = Some(p);
    }
}

/// Points along a cubic curve.
pub fn curve(a: Vec2, b: Vec2, c: Vec2, d: Vec2) -> impl Iterator<Item = Vec2> {
    (0..=12).map(move |i| {
        let t = i as f32 / 12.0;
        let u = 1.0 - t;
        a * (u * u * u) + b * (3.0 * u * u * t) + c * (3.0 * u * t * t) + d * (t * t * t)
    })
}
