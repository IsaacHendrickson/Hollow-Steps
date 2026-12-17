//! Variation: each play a little louder or quieter and, where a copy was made for it,
//! lower or higher. Seeded, with no wall clock. A spread of 0 changes nothing.

use super::{Play, SoundConfig};
use crate::events::GameEvent;
use crate::particles::Rng;

/// The most a cue's `volume_spread` may be: a fraction of its volume, either way.
pub const MAX_VOLUME_SPREAD: f32 = 0.5;
/// The most a cue's `pitch_spread` may be: a fraction of its pitch, either way.
pub const MAX_PITCH_SPREAD: f32 = 0.2;

/// How much one cue varies from play to play.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Spread {
    pub volume: f32,
    pub pitch: f32,
}

impl Spread {
    pub(super) fn validate(&self, on: GameEvent) -> Result<(), String> {
        for (field, value, max) in [
            ("volume_spread", self.volume, MAX_VOLUME_SPREAD),
            ("pitch_spread", self.pitch, MAX_PITCH_SPREAD),
        ] {
            if !(0.0..=max).contains(&value) {
                return Err(format!(
                    "audio cue for {on:?}: {field} must be between 0 and {max}"
                ));
            }
        }
        Ok(())
    }
}

/// Every cue's spread, read from the same `audio.ron` as the cues.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Spreads(pub(super) Vec<(GameEvent, Spread)>);

impl Spreads {
    /// The spread of `event`'s cue; none for an event with no cue.
    pub fn for_event(&self, event: GameEvent) -> Spread {
        self.0
            .iter()
            .find(|(on, _)| *on == event)
            .map_or_else(Spread::default, |(_, spread)| *spread)
    }

    /// The widest pitch spread among the cues that play `sound`: how far apart to make its
    /// lower and higher copies.
    pub fn pitch_for_sound(&self, config: &SoundConfig, sound: &str) -> f32 {
        config
            .cues
            .iter()
            .filter(|cue| cue.sound == sound)
            .map(|cue| self.for_event(cue.on).pitch)
            .fold(0.0, f32::max)
    }
}

/// Which loaded copy of a sound to play.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pitch {
    Lower,
    Normal,
    Higher,
}

/// A play after variation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Varied<'a> {
    pub play: Play<'a>,
    pub pitch: Pitch,
}

impl SoundConfig {
    /// Like `plan_scaled`, with each play varied by its cue's spread. The volume stays
    /// between 0 and 1, and a cue with no spread is exactly what `plan_scaled` gives.
    pub fn plan_varied(
        &self,
        spreads: &Spreads,
        events: impl IntoIterator<Item = GameEvent>,
        level: f32,
        random: &mut Rng,
    ) -> Vec<Varied<'_>> {
        events
            .into_iter()
            .filter_map(|event| {
                let mut play = self.plan_scaled([event], level).pop()?;
                let spread = spreads.for_event(event);
                if spread.volume > 0.0 {
                    let factor = 1.0 + spread.volume * (2.0 * random.unit() - 1.0);
                    play.volume = (play.volume * factor).clamp(0.0, 1.0);
                }
                let mut pitch = Pitch::Normal;
                if spread.pitch > 0.0 {
                    pitch = match random.next_u64() % 3 {
                        0 => Pitch::Lower,
                        1 => Pitch::Normal,
                        _ => Pitch::Higher,
                    };
                }
                Some(Varied { play, pitch })
            })
            .collect()
    }
}
