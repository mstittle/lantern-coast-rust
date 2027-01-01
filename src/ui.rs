//! The score line, and the start, pause and game-over card.
use crate::config::{H as H64, W as W64};
use crate::render::{CORAL, INK, LAMP};
use crate::view::*;
use crate::world::{Phase, World};
use macroquad::prelude::*;

const W: f32 = W64 as f32;
const H: f32 = H64 as f32;
const KEYS: &str = "A, S, D fire from the left, middle or right lighthouse · P pauses · M mutes";

/// Playfield units per window pixel: keeps text readable when the game is
/// small, and lets it grow with the game in a large window.
fn unit(view: View) -> f32 {
    (1.0 / view.scale).max(0.8)
}

pub fn hud(w: &World, best: u32, view: View, fonts: &Fonts) {
    let u = unit(view);
    let size = (0.024 * W / u).clamp(14.0, 20.0) * u;
    let (gap, y) = (size * 0.28, 10.0 * u + size);
    for (label, value, align) in [("Score", w.score, 0.0), ("Wave", w.wave, 0.5), ("Best", best, 1.0)] {
        let value = value.to_string();
        let first = view.text_width(label, &fonts.medium, size) + gap;
        let total = first + view.text_width(&value, &fonts.bold, size);
        let x = 14.0 * u + (W - 28.0 * u - total) * align;
        for (dy, label_color, value_color) in [(2.0 * u, 0x000000, 0x000000), (0.0, INK, LAMP)] {
            let a = if dy > 0.0 { 0.47 } else { 1.0 };
            view.text(label, x, y + dy, 0.0, &fonts.medium, size, fade(rgb(label_color), a));
            view.text(&value, x + first, y + dy, 0.0, &fonts.bold, size, fade(rgb(value_color), a));
        }
    }
}

fn card_text(w: &World) -> Option<(&'static str, String, &'static str)> {
    Some(match w.phase {
        Phase::Play => return None,
        Phase::Title => (
            "Lantern Coast",
            "Meteors are falling on the village. Click or tap the sky, and the lighthouse cat sends up a lantern flare from \
             the nearest lighthouse. Its glow burns up any meteor it touches. Aim ahead of them, and watch for meteors \
             that split."
                .into(),
            "Start",
        ),
        Phase::Paused => ("Paused", "Press P to keep going.".into(), "Resume"),
        Phase::Resume => ("Welcome back", format!("Pick up at wave {} with {} points.", w.wave, w.score), "Resume"),
        Phase::Over => {
            let waves = w.wave - 1;
            let s = if waves == 1 { "" } else { "s" };
            let text = format!("You held the coast for {waves} full wave{s} and scored {}.", w.score);
            ("The lights went out", text, "Play again")
        }
    })
}

fn wrap(text: &str, width: f32, measure: impl Fn(&str) -> f32) -> Vec<String> {
    let mut lines = vec![String::new()];
    for word in text.split(' ') {
        let line = lines.last_mut().unwrap();
        let longer = if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
        if line.is_empty() || measure(&longer) <= width { *line = longer } else { lines.push(word.to_string()) }
    }
    lines
}

/// Draws the card for the current phase, if it has one. Returns its button.
pub fn card(w: &World, view: View, fonts: &Fonts, cursor: Vec2) -> Option<Rect> {
    let (title, text, button) = card_text(w)?;
    let mut u = unit(view);
    // Shrink until everything fits, for very small windows.
    let (title_size, lines, keys, height) = loop {
        let wide = W - 40.0 * u;
        let wrapped = |t: &str, size: f32| wrap(t, wide.min(544.0 * u), |l| view.text_width(l, &fonts.medium, size));
        let title_size = (0.06 * W / u).clamp(28.0, 52.0) * u;
        let (lines, keys) = (wrapped(&text, 16.0 * u), wrapped(KEYS, 14.0 * u));
        let height = title_size * 1.05 + (6.0 + 24.0 * lines.len() as f32 + 14.0 + 48.0 + 12.0 + 21.0 * keys.len() as f32) * u;
        if height <= H - 16.0 || u < 0.5 { break (title_size, lines, keys, height); }
        u *= 0.95;
    };

    draw_rectangle(0.0, 0.0, W, H, fade(rgb(0x081c22), 0.69));
    let mid = W / 2.0;
    let mut y = (H - height) / 2.0;
    view.text(title, mid, y + title_size * 0.85, 0.5, &fonts.bold, title_size, rgb(LAMP));
    y += title_size * 1.05 + 6.0 * u;
    for l in &lines {
        view.text(l, mid, y + 17.0 * u, 0.5, &fonts.medium, 16.0 * u, rgb(INK));
        y += 24.0 * u;
    }
    y += 14.0 * u;
    let bw = view.text_width(button, &fonts.medium, 18.0 * u) + 56.0 * u;
    let rect = Rect::new(mid - bw / 2.0, y, bw, 48.0 * u);
    let coral = rgb(if rect.contains(cursor) { 0xff8273 } else { CORAL });
    let r = rect.h / 2.0;
    draw_rectangle(rect.x + r, rect.y, rect.w - rect.h, rect.h, coral);
    disc(rect.x + r, rect.y + r, r, coral);
    disc(rect.right() - r, rect.y + r, r, coral);
    view.text(button, mid, y + 30.0 * u, 0.5, &fonts.medium, 18.0 * u, rgb(0x2a0d08));
    y += (48.0 + 12.0) * u;
    for l in &keys {
        view.text(l, mid, y + 15.0 * u, 0.5, &fonts.medium, 14.0 * u, fade(rgb(INK), 0.75));
        y += 21.0 * u;
    }
    Some(rect)
}
