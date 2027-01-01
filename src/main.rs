//! Lantern Coast, a small missile-defense style game. This file opens the
//! window, reads the controls and runs the frame loop.
mod audio;
mod cat;
mod config;
mod host;
mod render;
mod ui;
mod view;
mod world;

use audio::Sounds;
use macroquad::{
    experimental::coroutines::start_coroutine,
    miniquad::{date, window, CursorIcon},
    prelude::*,
};
use std::{
    collections::HashSet,
    sync::{Arc, OnceLock},
};
use view::{Fonts, View};
use world::{Event, Phase, Snapshot, World};

fn window_conf() -> Conf {
    Conf {
        window_title: "Lantern Coast".into(),
        window_width: 960,
        window_height: 720,
        high_dpi: true,
        sample_count: 4,
        ..Default::default()
    }
}

/// Where the pointer is, in playfield units, and where it was pressed this frame.
struct Pointer { at: Vec2, mouse: (f32, f32), held: HashSet<u64> }

impl Pointer {
    fn read(&mut self, view: View) -> Vec<Vec2> {
        let mut presses = vec![];
        if mouse_position() != self.mouse {
            self.mouse = mouse_position();
            self.at = view.to_world(self.mouse.0, self.mouse.1);
        }
        for b in [MouseButton::Left, MouseButton::Right, MouseButton::Middle] {
            if is_mouse_button_pressed(b) { presses.push(self.at); }
        }
        for t in touches() {
            // By id rather than by phase, so a tap shorter than a frame still counts.
            let p = t.position / window::dpi_scale();
            self.at = view.to_world(p.x, p.y);
            if self.held.insert(t.id) { presses.push(self.at); }
            if matches!(t.phase, TouchPhase::Ended | TouchPhase::Cancelled) { self.held.remove(&t.id); }
        }
        presses
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let seed = date::now().to_bits();
    let mut world = World::new((seed ^ (seed >> 32)) as u32);
    let mut best = host::load_best();
    let mut resume_from: Option<Snapshot> = None;
    let mut muted = false;

    // The game starts at once; sounds join in when they are ready.
    let sounds: Arc<OnceLock<Sounds>> = Arc::default();
    let slot = sounds.clone();
    start_coroutine(async move {
        if let Some(s) = Sounds::load().await { let _ = slot.set(s); }
    });

    let fonts = Fonts::load();
    let mut keeper = cat::Keeper::new();
    let mut pointer = Pointer { at: vec2(400.0, 200.0), mouse: mouse_position(), held: HashSet::new() };
    let mut button: Option<Rect> = None;
    let mut icon = CursorIcon::Default;
    simulate_mouse_with_touch(false);

    loop {
        let view = View::current();
        let sound = sounds.get().filter(|_| !muted);

        if world.phase == Phase::Title && resume_from.is_none() {
            resume_from = host::resume();
            if let Some(s) = resume_from {
                (world.phase, world.wave, world.score) = (Phase::Resume, s.wave, s.score);
            }
        }

        // The card's button, by pointer or keyboard.
        let presses = pointer.read(view);
        let confirm = is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::KpEnter) || is_key_pressed(KeyCode::Space);
        if let Some(b) = button {
            if confirm || presses.iter().any(|&p| b.contains(p)) {
                if world.phase != Phase::Paused {
                    world.reset(resume_from.take().filter(|_| world.phase == Phase::Resume));
                    if let Some(s) = sound { s.wave_start(); }
                }
                world.phase = Phase::Play;
            }
        } else {
            for p in presses { world.fire(p.x as f64, p.y as f64, None); }
        }

        // Characters rather than key positions, so the letters hold on any layout.
        while let Some(c) = get_char_pressed() {
            let c = c.to_ascii_lowercase();
            if let Some(i) = config::TOWER_KEYS.iter().position(|&k| k == c) {
                world.fire(pointer.at.x as f64, pointer.at.y as f64, Some(i));
            }
            match (c, world.phase) {
                ('p', Phase::Play) => world.phase = Phase::Paused,
                ('p', Phase::Paused) => world.phase = Phase::Play,
                ('m', _) => muted = !muted,
                _ => {}
            }
        }

        world.update(get_frame_time().min(0.05) as f64);
        let mut fired = false;
        for e in std::mem::take(&mut world.events) {
            fired |= e == Event::Fire;
            if let Some(s) = sound { s.play(e); }
            if e == Event::GameOver && world.score > best {
                best = world.score;
                host::save_best(best);
            }
        }
        keeper.update(&world, pointer.at, get_frame_time().min(0.05), fired);
        host::keep(world.snapshot());

        clear_background(Color::from_hex(0x081c22));
        render::draw(&world, view, &fonts, pointer.at, get_time() as f32, &keeper);
        view.apply(Vec2::ZERO);
        // On a phone the card needs the whole view.
        if world.phase == Phase::Play || view.scale > 0.6 { ui::hud(&world, best, view, &fonts); }
        button = ui::card(&world, view, &fonts, pointer.at);

        let want = match button {
            Some(b) if b.contains(pointer.at) => CursorIcon::Pointer,
            Some(_) => CursorIcon::Default,
            None => CursorIcon::Crosshair,
        };
        if want != icon {
            icon = want;
            window::set_mouse_cursor(icon);
        }
        view::seal();
        next_frame().await
    }
}
