//! Sound effects, synthesized into memory when the game starts.
use crate::world::Event;
use macroquad::audio::{load_sound_from_bytes, play_sound_once, Sound};
use std::f32::consts::TAU;

const RATE: f32 = 44_100.0;

#[derive(Clone, Copy)]
enum Wave { Sine, Triangle, Square, Saw }

struct Tone { at: f32, from: f32, to: f32, secs: f32, wave: Wave, volume: f32 }

impl Wave {
    /// Summed from harmonics below the cutoff, like Web Audio, to avoid harsh aliasing.
    fn sample(self, phase: f32, freq: f32) -> f32 {
        let top = (RATE / 2.0 / freq) as i32;
        let odd = || (1..=top).step_by(2);
        let sin = |n: i32| (phase * n as f32).sin();
        match self {
            Wave::Sine => sin(1),
            Wave::Triangle => {
                odd().take(8).map(|n| if n % 4 == 1 { sin(n) } else { -sin(n) } / (n * n) as f32).sum::<f32>() * 0.81
            }
            Wave::Square => odd().map(|n| sin(n) / n as f32).sum::<f32>() * 1.08,
            Wave::Saw => (1..=top.min(60)).map(|n| sin(n) / n as f32).sum::<f32>() * 0.54,
        }
    }
}

/// Mixes the tones into a 16-bit mono WAV file.
fn wav(tones: &[Tone]) -> Vec<u8> {
    let secs = tones.iter().map(|t| t.at + t.secs).fold(0.0, f32::max);
    let mut mix = vec![0.0f32; (secs * RATE) as usize + 1];
    for t in tones {
        let (start, n) = ((t.at * RATE) as usize, (t.secs * RATE) as usize);
        let mut phase = 0.0f32;
        for i in 0..n {
            let k = i as f32 / n as f32;
            let freq = t.from * (t.to / t.from).powf(k);
            let gain = t.volume * (0.001 / t.volume).powf(k);
            mix[start + i] += t.wave.sample(phase, freq) * gain;
            phase = (phase + TAU * freq / RATE) % TAU;
        }
    }
    let size = mix.len() as u32 * 2;
    let mut out = Vec::with_capacity(44 + size as usize);
    out.extend(b"RIFF");
    out.extend((36 + size).to_le_bytes());
    out.extend(b"WAVEfmt ");
    out.extend(16u32.to_le_bytes());
    out.extend(1u16.to_le_bytes()); // PCM
    out.extend(1u16.to_le_bytes()); // mono
    out.extend((RATE as u32).to_le_bytes());
    out.extend((RATE as u32 * 2).to_le_bytes());
    out.extend(2u16.to_le_bytes());
    out.extend(16u16.to_le_bytes());
    out.extend(b"data");
    out.extend(size.to_le_bytes());
    for s in mix { out.extend(((s.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes()); }
    out
}

pub struct Sounds { fire: Sound, bloom: Sound, pop: Sound, hit: Sound, chime: Sound, over: Sound }

impl Sounds {
    pub async fn load() -> Option<Sounds> {
        use Wave::*;
        let tone = |at, from, to, secs, wave, volume| Tone { at, from, to, secs, wave, volume };
        let notes = |notes: [f32; 3], gap: f32, secs, volume| {
            wav(&[0, 1, 2].map(|i| tone(i as f32 * gap, notes[i], notes[i], secs, Triangle, volume)))
        };
        let load = |bytes: Vec<u8>| async move { load_sound_from_bytes(&bytes).await.ok() };
        Some(Sounds {
            fire: load(wav(&[tone(0.0, 520.0, 980.0, 0.18, Triangle, 0.08)])).await?,
            bloom: load(wav(&[
                tone(0.0, 330.0, 660.0, 0.35, Sine, 0.12),
                tone(0.0, 495.0, 990.0, 0.35, Sine, 0.06),
            ])).await?,
            pop: load(wav(&[tone(0.0, 880.0, 1320.0, 0.12, Square, 0.04)])).await?,
            hit: load(wav(&[tone(0.0, 180.0, 50.0, 0.4, Saw, 0.12)])).await?,
            chime: load(notes([523.0, 659.0, 784.0], 0.12, 0.25, 0.1)).await?,
            over: load(notes([392.0, 330.0, 262.0], 0.22, 0.4, 0.12)).await?,
        })
    }

    pub fn play(&self, e: Event) {
        play_sound_once(match e {
            Event::Fire => &self.fire,
            Event::Bloom => &self.bloom,
            Event::Pop => &self.pop,
            Event::Hit => &self.hit,
            Event::WaveCleared => &self.chime,
            Event::GameOver => &self.over,
        });
    }

    pub fn wave_start(&self) {
        play_sound_once(&self.chime);
    }
}
