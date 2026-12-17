//! Takes: several recordings of one sound, so it does not sound the same every time.
//!
//! For a sound `swing`, the files `swing_1` to `swing_8` (`.wav` or `.ogg`) are its takes,
//! and gaps in the numbering are fine. With at least one take only takes play; with none,
//! `swing` plays.

use std::path::{Path, PathBuf};

use super::{find_file, find_sound_file, is_valid_name};
use crate::particles::Rng;

/// The highest take number looked for.
pub const MAX_TAKES: u32 = 8;

/// The take files of sound `name` in `dir`, in number order; `.wav` wins over `.ogg` for
/// the same number. Empty when `name` is not a valid sound name.
pub fn find_takes(dir: &Path, name: &str) -> Vec<PathBuf> {
    if !is_valid_name(name) {
        return Vec::new();
    }
    (1..=MAX_TAKES)
        .filter_map(|take| find_file(dir, &format!("{name}_{take}")))
        .collect()
}

/// Loads what sound `name` plays: every take that `load` accepts or, when there is no such
/// take, the plain file. Empty means the sound is silent.
pub fn load_takes<T>(dir: &Path, name: &str, mut load: impl FnMut(&Path) -> Option<T>) -> Vec<T> {
    let takes: Vec<T> = find_takes(dir, name)
        .iter()
        .filter_map(|path| load(path))
        .collect();
    if !takes.is_empty() {
        return takes;
    }
    find_sound_file(dir, name)
        .and_then(|path| load(&path))
        .into_iter()
        .collect()
}

/// Chooses which take to play. Seeded, so the same seed gives the same order.
#[derive(Clone, Debug)]
pub struct TakePicker {
    random: Rng,
    last: Option<usize>,
}

impl TakePicker {
    pub fn new(seed: u64) -> Self {
        Self {
            random: Rng::new(seed),
            last: None,
        }
    }

    /// The index of the take to play out of `count`, never the previous one again when
    /// there are two or more. 0 when there is nothing to choose.
    pub fn pick(&mut self, count: usize) -> usize {
        let index = match self.last {
            // Choose among the others, then step over the previous one.
            Some(last) if last < count && count > 1 => {
                let other = self.below(count - 1);
                other + usize::from(other >= last)
            }
            _ => self.below(count),
        };
        self.last = Some(index);
        index
    }

    fn below(&mut self, count: usize) -> usize {
        match count {
            0 => 0,
            _ => (self.random.next_u64() % count as u64) as usize,
        }
    }
}
