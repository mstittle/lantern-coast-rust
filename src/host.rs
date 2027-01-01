//! What differs between the browser and the desktop: where the best score is
//! kept, and resuming after a page update. The browser side is web/host.js.
use crate::world::Snapshot;

#[cfg(target_arch = "wasm32")]
mod imp {
    use super::Snapshot;

    extern "C" {
        fn lc_best_load() -> f64;
        fn lc_best_save(score: f64);
        fn lc_snapshot(wave: f64, score: f64, homes: f64);
        fn lc_resume(field: u32) -> f64;
    }

    #[no_mangle]
    pub extern "C" fn lantern_host_crate_version() -> u32 {
        1
    }

    pub fn load_best() -> u32 {
        unsafe { lc_best_load() as u32 }
    }
    pub fn save_best(score: u32) {
        unsafe { lc_best_save(score as f64) }
    }
    pub fn keep(snapshot: Option<Snapshot>) {
        let (wave, score, homes) = snapshot.map_or((0, 0, 0), |s| {
            (s.wave, s.score, (0..6).map(|i| (s.homes[i] as u32) << i).sum())
        });
        unsafe { lc_snapshot(wave as f64, score as f64, homes as f64) }
    }
    pub fn resume() -> Option<Snapshot> {
        let [wave, score, homes] = [0, 1, 2].map(|i| unsafe { lc_resume(i) } as u32);
        (wave > 0).then(|| Snapshot { wave, score, homes: std::array::from_fn(|i| homes >> i & 1 == 1) })
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod imp {
    use super::Snapshot;
    use std::{env, fs, path::PathBuf};

    fn file() -> Option<PathBuf> {
        let home = env::var_os("HOME").or_else(|| env::var_os("USERPROFILE"))?;
        Some(PathBuf::from(home).join(".lantern-coast-best"))
    }
    pub fn load_best() -> u32 {
        file().and_then(|f| fs::read_to_string(f).ok()).and_then(|s| s.trim().parse().ok()).unwrap_or(0)
    }
    pub fn save_best(score: u32) {
        if let Some(f) = file() {
            let _ = fs::write(f, score.to_string()); // saving is optional
        }
    }
    pub fn keep(_: Option<Snapshot>) {}
    pub fn resume() -> Option<Snapshot> {
        None
    }
}

pub use imp::*;
