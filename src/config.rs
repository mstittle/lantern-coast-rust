//! Sizes, positions, scoring and the difficulty curve.

/// Logical playfield size. The view is scaled to fit the window.
pub const W: f64 = 800.0;
pub const H: f64 = 600.0;
/// Y of the shoreline that cottages and lighthouses stand on.
pub const GROUND: f64 = 548.0;

pub const FLARES_PER_TOWER: u32 = 10;
pub const TOWER_X: [f64; 3] = [70.0, 400.0, 730.0];
pub const TOWER_KEYS: [char; 3] = ['a', 's', 'd'];
pub const HOME_X: [f64; 6] = [160.0, 230.0, 300.0, 500.0, 570.0, 640.0];
pub const HOME_HUES: [f32; 6] = [12.0, 170.0, 45.0, 330.0, 190.0, 25.0];

pub const FLARE_SPEED: f64 = 400.0;
pub const FLARE_SPEED_MIDDLE: f64 = 520.0;
pub const BLOOM_MAX_R: f64 = 44.0;
pub const BLOOM_GROW: f64 = 0.5;
pub const BLOOM_HOLD: f64 = 0.9;
pub const BLOOM_END: f64 = 1.4;

pub const POINTS_PER_METEOR: u32 = 25; // multiplied by the wave number
pub const BONUS_PER_HOME: u32 = 100;
pub const BONUS_PER_FLARE: u32 = 5;
pub const WAVE_BREAK: f64 = 2.6; // seconds between waves

pub const HIT_RADIUS_HOME: f64 = 26.0;
pub const HIT_RADIUS_TOWER: f64 = 28.0;

// Difficulty curve. `roll` is a random number from 0 to 1.
pub fn meteors_in_wave(wave: u32) -> u32 {
    8 + wave * 3
}
pub fn meteor_speed(wave: u32, roll: f64) -> f64 {
    28.0 + wave as f64 * 7.0 + roll * 12.0
}
pub fn spawn_gap(wave: u32, roll: f64) -> f64 {
    (1.6 - wave as f64 * 0.1).max(0.35) * (0.5 + roll)
}
pub fn split_chance(wave: u32) -> f64 {
    if wave >= 2 { 0.18 + wave as f64 * 0.02 } else { 0.0 }
}
