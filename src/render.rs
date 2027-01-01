//! Draws the world.
use crate::cat::Keeper;
use crate::config::{GROUND as GROUND64, H as H64, TOWER_KEYS, W as W64};
use crate::view::*;
use crate::world::{Home, Phase, Tint, Tower, World};
use macroquad::prelude::*;

const W: f32 = W64 as f32;
const H: f32 = H64 as f32;
const GROUND: f32 = GROUND64 as f32;
/// Drawn past the edges, so the shaking view never shows a gap.
const MARGIN: f32 = 10.0;

pub const LAMP: u32 = 0xffe6a3;
pub const CORAL: u32 = 0xff6b5a;
pub const INK: u32 = 0xf4efe4;
const SEA: u32 = 0x3fb6a8;
const EMBER: u32 = 0xffb38a;

pub fn draw(w: &World, view: View, fonts: &Fonts, cursor: Vec2, now: f32, keeper: &Keeper) {
    let jolt = || rand::gen_range(-0.5, 0.5) * w.shake as f32;
    view.apply(vec2(jolt(), jolt()));
    sky(w);
    shore(now);
    for h in &w.homes { home(h, now); }
    for (t, key) in w.towers.iter().zip(TOWER_KEYS) { tower(t, key, view, fonts); }
    keeper.draw(w, now);
    meteors(w);
    flares(w);
    blooms(w);
    for s in &w.sparks {
        let c = rgb(match s.tint { Tint::Lamp => LAMP, Tint::Coral => CORAL, Tint::Ember => EMBER });
        draw_rectangle(s.x as f32 - 1.5, s.y as f32 - 1.5, 3.0, 3.0, fade(c, s.life.min(1.0) as f32));
    }
    if w.phase == Phase::Play {
        if w.bonus_t > 0.0 {
            view.text(&format!("Wave {} incoming", w.wave), W / 2.0, 230.0, 0.5, &fonts.bold, 34.0, rgb(LAMP));
            view.text(&w.bonus_msg, W / 2.0, 266.0, 0.5, &fonts.medium, 18.0, rgb(INK));
        }
        crosshair(cursor);
    }
}

fn sky(w: &World) {
    let row = |y: f32, c: u32| (vec2(-MARGIN, y), vec2(W + MARGIN, y), rgb(c));
    strip([row(-MARGIN, 0x0a1f2b), row(0.0, 0x0a1f2b), row(GROUND * 0.7, 0x12404a), row(GROUND, 0x1d6b6a)].into_iter());
    for s in &w.stars {
        disc(s.x as f32, s.y as f32, s.r as f32, fade(rgb(INK), 0.4 + 0.4 * (s.t as f32 * 2.0).sin()));
    }
    // crescent moon
    disc(660.0, 90.0, 30.0, rgb(0xf6e9c8));
    disc(674.0, 82.0, 26.0, rgb(0x0d2b33));
    // far hills
    strip((-1..=21).map(|i| {
        let x = i as f32 * 40.0;
        let top = GROUND - 30.0 - 18.0 * (x / 90.0).sin() - 10.0 * (x / 37.0).sin();
        (vec2(x, top), vec2(x, GROUND), rgb(0x0f3a40))
    }));
}

fn shore(now: f32) {
    let width = W + MARGIN * 2.0;
    draw_rectangle(-MARGIN, GROUND, width, H - GROUND + MARGIN, rgb(0x0b2530));
    draw_rectangle(-MARGIN, GROUND, width, 8.0, rgb(0xc9b48a));
    for i in 0..4 {
        let y = GROUND + 18.0 + i as f32 * 9.0;
        let shift = (now * 25.0 + i as f32 * 30.0) % 40.0;
        for n in -1..=20 {
            let x = n as f32 * 40.0 + shift;
            strip((0..=6).map(|k| {
                let t = k as f32 / 6.0;
                let crest = vec2(x + t * 20.0, y - 8.0 * t * (1.0 - t));
                (crest - vec2(0.0, 1.0), crest + vec2(0.0, 1.0), fade(rgb(SEA), 0.33))
            }));
        }
    }
}

fn home(h: &Home, now: f32) {
    let (x, y) = (h.x as f32, GROUND);
    if !h.alive {
        draw_rectangle(x - 16.0, y - 8.0, 32.0, 8.0, rgb(0x2a3a3c));
        disc(x, y - 6.0, 6.0 + (now / 0.15).sin() * 2.0, fade(rgb(CORAL), 0.33));
        return;
    }
    draw_rectangle(x - 16.0, y - 26.0, 32.0, 26.0, hsl(h.hue, 0.55, 0.62));
    draw_triangle(vec2(x - 20.0, y - 24.0), vec2(x, y - 40.0), vec2(x + 20.0, y - 24.0), rgb(0x5b2a2a));
    draw_rectangle(x - 10.0, y - 18.0, 7.0, 7.0, rgb(LAMP));
    draw_rectangle(x + 3.0, y - 18.0, 7.0, 7.0, rgb(LAMP));
    draw_rectangle(x - 3.0, y - 10.0, 6.0, 10.0, rgb(0x3b2220));
}

fn tower(t: &Tower, key: char, view: View, fonts: &Fonts) {
    let (x, y) = (t.x as f32, GROUND);
    let body = rgb(if t.alive { INK } else { 0x3a4648 });
    quad([(x - 14.0, y), (x - 9.0, y - 46.0), (x + 9.0, y - 46.0), (x + 14.0, y)], body);
    if t.alive {
        draw_rectangle(x - 12.0, y - 18.0, 24.0, 7.0, rgb(CORAL));
        draw_rectangle(x - 10.0, y - 36.0, 20.0, 6.0, rgb(CORAL));
    }
    draw_rectangle(x - 11.0, y - 52.0, 22.0, 6.0, rgb(0x2b3f44));
    if t.alive {
        disc(x, y - 56.0, 7.0, rgb(if t.ammo > 0 { LAMP } else { 0x6b6b55 }));
        if t.ammo > 0 { disc(x, y - 56.0, 22.0, fade(rgb(LAMP), 0.15)); }
    }
    let label = if t.alive { format!("{} · {}", key.to_ascii_uppercase(), t.ammo) } else { "out".into() };
    view.text(&label, x, y + 44.0, 0.5, &fonts.medium, 13.0, rgb(INK));
}

fn meteors(w: &World) {
    for m in &w.meteors {
        let (x, y) = (m.x as f32, m.y as f32);
        let coral = rgb(CORAL);
        gradient_line(vec2(m.sx as f32, m.sy as f32), vec2(x, y), 3.0, fade(coral, 0.0), fade(coral, 0.8));
        if m.can_split { disc(x, y, 5.0, rgb(0xffb0ff)) } else { disc(x, y, 4.0, rgb(0xffd2a8)) }
    }
}

fn flares(w: &World) {
    for f in &w.flares {
        let (from, at) = (vec2(f.sx as f32, f.sy as f32), vec2(f.x as f32, f.y as f32));
        let (dir, len) = ((at - from).normalize_or_zero(), at.distance(from));
        let mut d = 0.0;
        while d < len {
            let (a, b) = (from + dir * d, from + dir * (d + 4.0).min(len));
            draw_line(a.x, a.y, b.x, b.y, 2.0, fade(rgb(LAMP), 0.4));
            d += 10.0;
        }
        disc(at.x, at.y, 3.0, rgb(0xfff6d6));
        // target marker
        let (x, y, s, c) = (f.tx as f32, f.ty as f32, 5.0, fade(rgb(LAMP), 0.67));
        draw_line(x - s, y - s, x + s, y + s, 1.0, c);
        draw_line(x + s, y - s, x - s, y + s, 1.0, c);
    }
}

fn blooms(w: &World) {
    for b in &w.blooms {
        let r = b.r as f32 * if b.small { 0.6 } else { 1.0 };
        if r < 1.0 { continue; }
        glow(b.x as f32, b.y as f32, r, rgb(0xfffbe8), &[(0.5, fade(rgb(LAMP), 0.8)), (1.0, fade(rgb(SEA), 0.0))]);
    }
}

fn crosshair(c: Vec2) {
    let lamp = rgb(LAMP);
    draw_circle_lines(c.x, c.y, 8.25, 1.5, lamp);
    for dir in [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y] {
        let (a, b) = (c + dir * 5.0, c + dir * 14.0);
        draw_line(a.x, a.y, b.x, b.y, 1.5, lamp);
    }
}
