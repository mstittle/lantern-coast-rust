//! Game state and rules. Knows nothing about drawing, input or audio.
use crate::config::*;

pub struct Tower { pub x: f64, pub y: f64, pub ammo: u32, pub alive: bool }
pub struct Home { pub x: f64, pub alive: bool, pub hue: f32 }

pub struct Meteor {
    pub x: f64, pub y: f64,
    pub sx: f64, pub sy: f64,
    pub vx: f64, pub vy: f64,
    pub can_split: bool,
    split_y: f64,
    dead: bool,
}

pub struct Flare {
    pub x: f64, pub y: f64,
    pub sx: f64, pub sy: f64,
    pub tx: f64, pub ty: f64,
    vx: f64, vy: f64,
    left: f64,
}

pub struct Bloom { pub x: f64, pub y: f64, pub r: f64, t: f64, pub small: bool }
pub struct Star { pub x: f64, pub y: f64, pub r: f64, pub t: f64 }

#[derive(Clone, Copy)]
pub enum Tint { Lamp, Coral, Ember }
pub struct Spark { pub x: f64, pub y: f64, vx: f64, vy: f64, pub life: f64, pub tint: Tint }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Phase { Title, Play, Paused, Over, Resume }

/// What survives a page update: the game resumes at the start of this wave.
#[derive(Clone, Copy)]
pub struct Snapshot { pub wave: u32, pub score: u32, pub homes: [bool; 6] }

/// Things the world reports so the shell can play sounds and save the best score.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Event { Fire, Bloom, Pop, Hit, WaveCleared, GameOver }

/// A small seedable generator (mulberry32), so games can be replayed in tests.
pub struct Rng(pub u32);

impl Rng {
    pub fn roll(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x6D2B_79F5);
        let mut t = self.0;
        t = (t ^ (t >> 15)).wrapping_mul(t | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        (t ^ (t >> 14)) as f64 / 4_294_967_296.0
    }
}

pub struct World {
    pub phase: Phase,
    pub towers: [Tower; 3],
    pub homes: [Home; 6],
    pub meteors: Vec<Meteor>,
    pub flares: Vec<Flare>,
    pub blooms: Vec<Bloom>,
    pub sparks: Vec<Spark>,
    pub stars: Vec<Star>,
    pub score: u32,
    pub wave: u32,
    pub shake: f64,
    pub bonus_t: f64,
    pub bonus_msg: String,
    /// Drained by the shell every frame.
    pub events: Vec<Event>,
    to_spawn: u32,
    spawn_t: f64,
    rng: Rng,
}

impl World {
    pub fn new(seed: u32) -> Self {
        let mut rng = Rng(seed);
        let stars = (0..90)
            .map(|_| Star { x: rng.roll() * W, y: rng.roll() * 400.0, r: rng.roll() * 1.4 + 0.3, t: rng.roll() * 6.0 })
            .collect();
        World {
            phase: Phase::Title,
            towers: TOWER_X.map(|x| Tower { x, y: GROUND - 6.0, ammo: FLARES_PER_TOWER, alive: true }),
            homes: std::array::from_fn(|i| Home { x: HOME_X[i], alive: true, hue: HOME_HUES[i] }),
            meteors: vec![], flares: vec![], blooms: vec![], sparks: vec![],
            stars,
            score: 0, wave: 1,
            shake: 0.0, bonus_t: 0.0, bonus_msg: String::new(),
            events: vec![],
            to_spawn: 0, spawn_t: 0.0,
            rng,
        }
    }

    pub fn reset(&mut self, from: Option<Snapshot>) {
        let s = from.unwrap_or(Snapshot { wave: 1, score: 0, homes: [true; 6] });
        for (h, alive) in self.homes.iter_mut().zip(s.homes) { h.alive = alive; }
        self.score = s.score;
        self.wave = s.wave;
        self.start_wave();
    }

    pub fn snapshot(&self) -> Option<Snapshot> {
        matches!(self.phase, Phase::Play | Phase::Paused).then(|| Snapshot {
            wave: self.wave,
            score: self.score,
            homes: std::array::from_fn(|i| self.homes[i].alive),
        })
    }

    fn start_wave(&mut self) {
        for t in &mut self.towers { t.ammo = FLARES_PER_TOWER; t.alive = true; }
        self.meteors.clear(); self.flares.clear(); self.blooms.clear(); self.sparks.clear();
        self.to_spawn = meteors_in_wave(self.wave);
        self.spawn_t = 1.2;
    }

    fn spawn_meteor(&mut self, from: Option<(f64, f64)>) {
        let targets: Vec<f64> = self.homes.iter().filter(|h| h.alive).map(|h| h.x)
            .chain(self.towers.iter().filter(|t| t.alive).map(|t| t.x))
            .collect();
        if targets.is_empty() { return; }
        let tx = targets[(self.rng.roll() * targets.len() as f64) as usize];
        let (sx, sy) = from.unwrap_or_else(|| (self.rng.roll() * W, -10.0));
        let speed = meteor_speed(self.wave, self.rng.roll());
        let (dx, dy) = (tx - sx, GROUND - sy);
        let d = dx.hypot(dy);
        self.meteors.push(Meteor {
            x: sx, y: sy, sx, sy,
            vx: dx / d * speed, vy: dy / d * speed,
            can_split: from.is_none() && self.rng.roll() < split_chance(self.wave),
            split_y: 120.0 + self.rng.roll() * 180.0,
            dead: false,
        });
    }

    /// Launch a flare at (px, py) from tower `which`, or the nearest one with flares left.
    pub fn fire(&mut self, px: f64, py: f64, which: Option<usize>) {
        if self.phase != Phase::Play || py > GROUND - 30.0 { return; }
        let ready = |i: &usize| self.towers[*i].alive && self.towers[*i].ammo > 0;
        let gap = |i: usize| (self.towers[i].x - px).abs();
        let pick = match which {
            Some(i) => Some(i).filter(ready),
            None => (0..3).filter(ready).min_by(|&a, &b| gap(a).total_cmp(&gap(b))),
        };
        let Some(i) = pick else { return };
        let t = &mut self.towers[i];
        t.ammo -= 1;
        let speed = if i == 1 { FLARE_SPEED_MIDDLE } else { FLARE_SPEED };
        let (sx, sy) = (t.x, t.y - 24.0);
        // Never zero, so a shot aimed exactly at the lamp still goes off.
        let d = (px - sx).hypot(py - sy).max(1e-9);
        self.flares.push(Flare {
            x: sx, y: sy, sx, sy, tx: px, ty: py,
            vx: (px - sx) / d * speed, vy: (py - sy) / d * speed,
            left: d / speed,
        });
        self.events.push(Event::Fire);
    }

    fn burst(&mut self, x: f64, y: f64, tint: Tint, n: usize) {
        for _ in 0..n {
            let a = self.rng.roll() * std::f64::consts::TAU;
            let s = 30.0 + self.rng.roll() * 90.0;
            let life = 0.6 + self.rng.roll() * 0.5;
            self.sparks.push(Spark { x, y, vx: a.cos() * s, vy: a.sin() * s - 30.0, life, tint });
        }
    }

    pub fn update(&mut self, dt: f64) {
        for s in &mut self.stars { s.t += dt; }
        self.shake = (self.shake - dt * 20.0).max(0.0);
        if self.phase != Phase::Play { return; }
        if self.bonus_t > 0.0 {
            self.bonus_t -= dt;
            if self.bonus_t <= 0.0 { self.start_wave(); }
            return;
        }

        self.spawn_t -= dt;
        if self.to_spawn > 0 && self.spawn_t <= 0.0 {
            self.spawn_meteor(None);
            self.to_spawn -= 1;
            self.spawn_t = spawn_gap(self.wave, self.rng.roll());
        }

        self.update_flares(dt);
        self.update_blooms(dt);
        self.update_meteors(dt);
        self.sparks.retain_mut(|s| {
            s.x += s.vx * dt; s.y += s.vy * dt; s.vy += 60.0 * dt; s.life -= dt;
            s.life > 0.0
        });
        self.check_wave_end();
    }

    fn update_flares(&mut self, dt: f64) {
        let (blooms, events) = (&mut self.blooms, &mut self.events);
        self.flares.retain_mut(|f| {
            f.x += f.vx * dt; f.y += f.vy * dt; f.left -= dt;
            if f.left <= 0.0 {
                blooms.push(Bloom { x: f.tx, y: f.ty, r: 2.0, t: 0.0, small: false });
                events.push(Event::Bloom);
            }
            f.left > 0.0
        });
    }

    fn update_blooms(&mut self, dt: f64) {
        self.blooms.retain_mut(|b| {
            b.t += dt;
            b.r = if b.t < BLOOM_GROW {
                b.t / BLOOM_GROW * BLOOM_MAX_R
            } else if b.t < BLOOM_HOLD {
                BLOOM_MAX_R
            } else {
                (BLOOM_MAX_R * (1.0 - (b.t - BLOOM_HOLD) / (BLOOM_END - BLOOM_HOLD))).max(0.0)
            };
            b.t <= BLOOM_END
        });
    }

    fn update_meteors(&mut self, dt: f64) {
        // Indexed, because meteors that split add to the list during the loop
        // and the new ones move in the same frame.
        let mut i = 0;
        while i < self.meteors.len() {
            let m = &mut self.meteors[i];
            m.x += m.vx * dt; m.y += m.vy * dt;
            let (x, y) = (m.x, m.y);
            let split = m.can_split && y > m.split_y;
            if self.rng.roll() < 0.5 {
                let vx = (self.rng.roll() - 0.5) * 20.0;
                self.sparks.push(Spark { x, y, vx, vy: -10.0, life: 0.5, tint: Tint::Ember });
            }

            if split {
                self.meteors[i].dead = true;
                for _ in 0..3 { self.spawn_meteor(Some((x, y))); }
                self.events.push(Event::Pop);
            } else if self.blooms.iter().any(|b| (x - b.x).hypot(y - b.y) < b.r) {
                self.meteors[i].dead = true;
                self.score += POINTS_PER_METEOR * self.wave;
                self.blooms.push(Bloom { x, y, r: 2.0, t: 0.0, small: true });
                self.burst(x, y, Tint::Lamp, 10);
                self.events.push(Event::Pop);
            } else if y >= GROUND - 4.0 {
                self.meteors[i].dead = true;
                self.burst(x, GROUND, Tint::Coral, 24);
                self.shake = 8.0;
                self.events.push(Event::Hit);
                for h in &mut self.homes {
                    if (h.x - x).abs() < HIT_RADIUS_HOME { h.alive = false; }
                }
                for t in &mut self.towers {
                    if (t.x - x).abs() < HIT_RADIUS_TOWER { t.alive = false; t.ammo = 0; }
                }
            }
            i += 1;
        }
        self.meteors.retain(|m| !m.dead);
    }

    fn check_wave_end(&mut self) {
        let homes = self.homes.iter().filter(|h| h.alive).count() as u32;
        if homes == 0 {
            self.phase = Phase::Over;
            self.events.push(Event::GameOver);
            return;
        }
        if self.to_spawn == 0 && self.meteors.is_empty() && self.blooms.is_empty() && self.flares.is_empty() {
            let ammo: u32 = self.towers.iter().map(|t| t.ammo).sum();
            let bonus = ammo * BONUS_PER_FLARE + homes * BONUS_PER_HOME;
            self.score += bonus;
            self.bonus_msg = format!(
                "Wave {} cleared · {homes} cottages × {BONUS_PER_HOME} + {ammo} flares × {BONUS_PER_FLARE} = {bonus}",
                self.wave
            );
            self.wave += 1;
            self.bonus_t = WAVE_BREAK;
            self.events.push(Event::WaveCleared);
        }
    }
}

/// Plays the same seeded games as the TypeScript version and checks that every
/// sampled moment matches. `tests/trace.ts` records the expected values.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_the_typescript_version() {
        let mut lines = include_str!("../tests/trace.txt").lines();
        for seed in 1..=20 {
            let mut w = World::new(seed);
            w.reset(None);
            w.phase = Phase::Play;
            for frame in 1..=36_000 {
                // The bot: aim a little ahead of the lowest meteor.
                if frame % (20 + seed * 2) == 0 {
                    let mut low: Option<&Meteor> = None;
                    for m in &w.meteors { if low.map_or(true, |l| m.y > l.y) { low = Some(m); } }
                    if let Some((x, y)) = low.map(|m| (m.x + m.vx * 0.9, m.y + m.vy * 0.9)) { w.fire(x, y, None); }
                }
                w.update(1.0 / 60.0);
                let over = w.phase == Phase::Over;
                if frame % 60 != 0 && !over { continue; }
                let sum: f64 = w.meteors.iter().map(|m| m.x + m.y).sum::<f64>()
                    + w.flares.iter().map(|f| f.x + f.y).sum::<f64>()
                    + w.blooms.iter().map(|b| b.x + b.y + b.r).sum::<f64>()
                    + w.sparks.iter().map(|s| s.x + s.y).sum::<f64>();
                let got = [
                    seed as f64, frame as f64, w.score as f64, w.wave as f64,
                    w.meteors.len() as f64, w.flares.len() as f64, w.blooms.len() as f64, w.sparks.len() as f64,
                    w.towers.iter().map(|t| t.ammo).sum::<u32>() as f64,
                    w.homes.iter().filter(|h| h.alive).count() as f64,
                    sum,
                ];
                let line = lines.next().expect("trace ended early");
                let want: Vec<f64> = line.split(' ').map(|v| v.parse().unwrap()).collect();
                assert!(
                    got.len() == want.len() && got.iter().zip(&want).all(|(a, b)| (a - b).abs() < 1e-5),
                    "\n got {got:?}\nwant {want:?}"
                );
                if over { break; }
            }
        }
        assert!(lines.next().is_none(), "trace has more lines");
    }

    #[test]
    fn a_shot_at_the_lamp_itself_goes_off() {
        let mut w = World::new(1);
        w.reset(None);
        w.phase = Phase::Play;
        w.fire(400.0, 518.0, Some(1));
        w.update(1.0 / 60.0);
        assert_eq!((w.flares.len(), w.blooms.len()), (0, 1));
    }
}
