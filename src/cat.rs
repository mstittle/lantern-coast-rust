//! The lighthouse keeper: a tuxedo cat who stands on the lighthouse that fires
//! next. Only for show; the rules in world.rs know nothing about it.
use crate::config::{GROUND as GROUND64, W as W64};
use crate::render::LAMP;
use crate::view::*;
use crate::world::{Phase, World};
use macroquad::prelude::*;
use std::f32::consts::PI;

const W: f32 = W64 as f32;
const GROUND: f32 = GROUND64 as f32;
const SCALE: f32 = 0.72;
/// Seconds from one lighthouse to another.
const LEAP: f32 = 0.38;
const ROOF: f32 = GROUND - 62.0;
/// Where the cat waits once every lighthouse is gone, in place of a tower's number.
const BEACH: usize = 3;
/// How long the paw takes to come down after a flare.
const WAVE: f32 = 0.35;

const FUR: u32 = 0x34354d;
const FAR_FUR: u32 = 0x24253a;
const SHEEN: u32 = 0x565a7d;
const SNOW: u32 = 0xfffaf0;
const LINE: u32 = 0x1c1a40;
const RIM: u32 = 0xdfe8ff;
const EYE: u32 = 0xc8ea6a;

pub struct Keeper {
    at: Option<usize>,
    from: Vec2,
    t: f32,
    dir: f32,
    cheer: f32,
    stay: f32,
}

fn place(w: &World, i: usize) -> Vec2 {
    w.towers.get(i).map_or(vec2(W / 2.0 + 32.0, GROUND + 2.0), |t| vec2(t.x as f32, ROOF))
}

impl Keeper {
    pub fn new() -> Keeper {
        Keeper { at: None, from: Vec2::ZERO, t: LEAP, dir: 1.0, cheer: 0.0, stay: 0.0 }
    }

    /// Where the cat is, and whether it is in the air.
    fn position(&self, w: &World) -> (Vec2, bool) {
        let to = place(w, self.at.unwrap_or(1));
        if self.t >= LEAP { return (to, false); }
        let k = self.t / LEAP;
        (self.from.lerp(to, k) - vec2(0.0, (k * PI).sin() * 70.0), true)
    }

    fn move_to(&mut self, i: usize, w: &World) {
        if self.at == Some(i) { return; }
        if self.at.is_some() {
            self.from = self.position(w).0;
            self.t = 0.0;
            self.dir = if place(w, i).x < self.from.x { -1.0 } else { 1.0 };
        }
        self.at = Some(i);
    }

    /// `fired`: a flare went up since the last frame.
    pub fn update(&mut self, w: &World, cursor: Vec2, dt: f32, fired: bool) {
        self.t += dt;
        self.cheer = (self.cheer - dt).max(0.0);
        self.stay = (self.stay - dt).max(0.0);
        if let Some(f) = w.flares.last().filter(|_| fired) {
            // Be where the flare came from, and wave it off.
            (self.cheer, self.stay) = (WAVE, 0.6);
            if let Some(i) = w.towers.iter().position(|t| t.x == f.sx) { self.move_to(i, w); }
            if self.t >= LEAP { self.dir = if f.tx < f.sx { -1.0 } else { 1.0 }; }
            return;
        }
        if self.stay > 0.0 && self.at.is_some_and(|i| w.towers.get(i).is_some_and(|t| t.alive)) { return; }
        let gap = |i: usize| (w.towers[i].x as f32 - cursor.x).abs();
        let nearest = |ok: &dyn Fn(usize) -> bool| (0..3).filter(|&i| ok(i)).min_by(|&a, &b| gap(a).total_cmp(&gap(b)));
        let up = |i: usize| w.towers[i].alive;
        self.move_to(nearest(&|i| up(i) && w.towers[i].ammo > 0).or_else(|| nearest(&up)).unwrap_or(BEACH), w);
        let side = cursor.x - self.position(w).0.x;
        if self.t >= LEAP && side.abs() > 12.0 { self.dir = side.signum(); }
    }

    pub fn draw(&self, w: &World, now: f32) {
        let (at, air) = self.position(w);
        let pose = Pose {
            at, air, dir: self.dir,
            sway: (now / 0.42).sin(),
            paw: self.cheer / WAVE,
            sad: w.phase == Phase::Over,
            blink: now % 3.7 < 0.13,
        };
        // Black fur at night needs a pale rim, so the shape is drawn twice.
        pose.draw(true);
        pose.draw(false);
    }
}

struct Pose { at: Vec2, dir: f32, air: bool, sway: f32, paw: f32, sad: bool, blink: bool }

impl Pose {
    fn p(&self, x: f32, y: f32) -> Vec2 {
        self.at + vec2(x * self.dir, y) * SCALE
    }

    fn draw(&self, rim: bool) {
        let grow = if rim { 3.0 } else { 0.0 };
        let ink = |c: u32| rgb(if rim { RIM } else { c });
        let egg = |x: f32, y: f32, rx: f32, ry: f32, c: u32| {
            let m = self.p(x, y);
            ellipse(m.x, m.y, (rx + grow) * SCALE, (ry + grow) * SCALE, ink(c));
        };
        let line = |width: f32, c: u32, points: &[Vec2]| stroke(points.iter().copied(), (width + grow * 2.0) * SCALE, ink(c));
        let tri = |c: u32, a: (f32, f32), b: (f32, f32), d: (f32, f32)| {
            let [a, b, d] = [a, b, d].map(|q| self.p(q.0, q.1));
            draw_triangle(a, b, d, ink(c));
            if rim { stroke([a, b, d, a], grow * 2.0 * SCALE, rgb(RIM)); }
        };

        // tail with a white tip
        let s = self.sway * 4.0;
        let tail: Vec<Vec2> = curve(self.p(-15.0, -17.0), self.p(-32.0, -14.0), self.p(-20.0 - s, -34.0), self.p(-31.0 - s, -42.0)).collect();
        line(7.0, FUR, &tail);
        if !rim { line(7.0, SNOW, &[self.p(-28.0 - s, -37.0), self.p(-31.0 - s, -42.0)]); }
        // legs and white socks; one paw goes up with each flare
        let reach = if self.air { 9.0 } else { 0.0 };
        let legs = [
            (-8.0, -8.0 - reach, -3.0 - reach, FAR_FUR),
            (10.0, 10.0 + reach, -3.0 - reach, FAR_FUR),
            (-13.0, -13.0 - reach, -3.0 - reach, FUR),
            (5.0, 5.0 + reach + self.paw * 20.0, -3.0 - reach - self.paw * 30.0, FUR),
        ];
        for (x, fx, fy, c) in legs { line(7.0, c, &[self.p(x, -12.0), self.p(fx, fy)]); }
        if !rim { for (_, fx, fy, _) in legs { egg(fx + 0.6, fy, 4.4, 3.4, SNOW); } }
        // body and chest
        egg(-4.0, -16.0, 16.0, 9.5, FUR);
        if !rim {
            egg(-7.0, -21.0, 8.5, 2.0, SHEEN);
            egg(6.0, -15.0, 5.5, 7.0, SNOW);
        }
        // ears and head
        let (droop, lean) = if self.sad { (6.0, 2.4) } else { (0.0, 1.0) };
        for (x, side) in [(-0.5, -4.0), (16.5, 4.0)] {
            tri(FUR, (x - 7.5, -35.0), (x + side * lean, -52.0 + droop), (x + 7.5, -35.0));
        }
        egg(8.0, -31.0, 15.5, 12.5, FUR);
        if rim { return; }
        if !self.sad {
            for (x, side) in [(-0.5, -3.4), (16.5, 3.4)] { tri(0xffa9a8, (x - 2.6, -41.5), (x + side, -48.0), (x + 3.0, -41.5)); }
        }
        // white muzzle and blaze
        egg(10.5, -25.5, 10.0, 6.0, SNOW);
        tri(SNOW, (5.5, -27.5), (10.3, -42.0), (15.0, -27.5));
        for x in [3.0, 17.5] {
            if self.sad || self.blink {
                line(2.2, EYE, &[self.p(x - 3.2, -32.0), self.p(x + 3.2, -32.0)]);
                continue;
            }
            egg(x, -32.5, 3.9, 4.7, EYE);
            egg(x + 0.5, -32.5, 2.2, 3.9, LINE);
            egg(x + 1.2, -34.2, 1.1, 1.1, 0xffffff);
        }
        tri(0xf0718a, (8.5, -28.5), (12.5, -28.5), (10.5, -26.0));
        for k in [-1.0, 1.0] {
            let smile: Vec<Vec2> = arc(10.5 + k * 2.2, -25.4, 2.1, 2.1, 0.0, PI, 6).map(|q| self.p(q.x, q.y)).collect();
            line(1.5, LINE, &smile);
        }
        // collar and bell
        line(3.6, 0xff6b5a, &[self.p(1.0, -19.0), self.p(7.8, -17.4), self.p(14.0, -18.5)]);
        egg(10.0, -15.5, 2.8, 2.8, LAMP);
    }
}
