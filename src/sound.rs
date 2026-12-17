//! Sound hooks: which sound each `GameEvent` plays.
//!
//! Pure rules, no audio device. `data/audio.ron` maps events to sound names (an
//! `assets/audio.ron` replaces it whole); the front end turns a name into a file in
//! `assets/audio/` (or one of its numbered takes) and plays it. An event with no cue is
//! silent, and a cue whose file is missing plays nothing, so the game runs with no sound
//! files at all.

use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::assets::read_override;
use crate::events::GameEvent;

mod takes;
mod variation;
mod wav;
pub use takes::{find_takes, load_takes, TakePicker, MAX_TAKES};
pub use variation::{Pitch, Spread, Spreads, Varied, MAX_PITCH_SPREAD, MAX_VOLUME_SPREAD};
pub use wav::repitch_wav;

/// Name of the optional file in the assets folder that replaces the embedded defaults.
pub const FILE_NAME: &str = "audio.ron";
/// Folder inside the assets folder that holds the sound files.
pub const SOUND_DIR: &str = "audio";
/// File extensions a sound may have, in the order they are tried.
pub const EXTENSIONS: [&str; 2] = ["wav", "ogg"];
/// Longest sound name, in characters.
pub const MAX_NAME_LEN: usize = 32;

/// One mapping: when `on` happens, play `sound` at `volume`.
#[derive(Clone, Debug, PartialEq)]
pub struct Cue {
    pub on: GameEvent,
    /// File name without extension (lowercase letters, digits, underscores).
    pub sound: String,
    /// 0.0 (silent) to 1.0, before the master volume.
    pub volume: f32,
}

/// A sound to start now, with its final volume.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Play<'a> {
    pub sound: &'a str,
    pub volume: f32,
}

/// Sound tunables, from the embedded `data/audio.ron`. Each cue's variation is read with them
/// but kept apart, in `Spreads`.
#[derive(Clone, Debug, PartialEq)]
pub struct SoundConfig {
    /// 0.0 (silent) to 1.0; multiplies every cue's volume.
    pub master_volume: f32,
    pub cues: Vec<Cue>,
}

impl Default for SoundConfig {
    fn default() -> Self {
        Self::default_varied().0
    }
}

/// `audio.ron` as written.
#[derive(Deserialize)]
#[serde(rename = "SoundConfig", deny_unknown_fields)]
struct AudioFile {
    master_volume: f32,
    cues: Vec<FileCue>,
}

#[derive(Deserialize)]
#[serde(rename = "Cue", deny_unknown_fields)]
struct FileCue {
    on: GameEvent,
    sound: String,
    volume: f32,
    #[serde(default)]
    volume_spread: f32,
    #[serde(default)]
    pitch_spread: f32,
}

impl SoundConfig {
    pub fn from_ron(text: &str) -> Result<Self, String> {
        Self::from_ron_varied(text).map(|(config, _)| config)
    }

    /// The config and each cue's `volume_spread` and `pitch_spread`, 0 where not written.
    pub fn from_ron_varied(text: &str) -> Result<(Self, Spreads), String> {
        let file: AudioFile = ron::from_str(text).map_err(|error| format!("audio: {error}"))?;
        let mut cues = Vec::new();
        let mut spreads = Vec::new();
        for cue in file.cues {
            let spread = Spread {
                volume: cue.volume_spread,
                pitch: cue.pitch_spread,
            };
            spread.validate(cue.on)?;
            spreads.push((cue.on, spread));
            cues.push(Cue {
                on: cue.on,
                sound: cue.sound,
                volume: cue.volume,
            });
        }
        let config = Self {
            master_volume: file.master_volume,
            cues,
        };
        config.validate()?;
        Ok((config, Spreads(spreads)))
    }

    /// The embedded `data/audio.ron` with its spreads.
    pub fn default_varied() -> (Self, Spreads) {
        Self::from_ron_varied(include_str!("../data/audio.ron")).expect("valid audio defaults")
    }

    /// The `audio.ron` in `assets` if there is one (it replaces the defaults whole),
    /// otherwise the embedded `data/audio.ron`.
    pub fn load(assets: &Path) -> Result<Self, String> {
        Self::load_varied(assets).map(|(config, _)| config)
    }

    /// Like `load`, with each cue's spread.
    pub fn load_varied(assets: &Path) -> Result<(Self, Spreads), String> {
        match read_override(assets, FILE_NAME)? {
            Some(text) => Self::from_ron_varied(&text)
                .map_err(|error| format!("{}: {error}", assets.join(FILE_NAME).display())),
            None => Ok(Self::default_varied()),
        }
    }

    pub fn validate(&self) -> Result<(), String> {
        if !is_volume(self.master_volume) {
            return Err("audio master_volume must be between 0 and 1".into());
        }
        for (index, cue) in self.cues.iter().enumerate() {
            if !is_valid_name(&cue.sound) {
                return Err(format!(
                    "audio cue for {:?}: sound name {:?} must be 1 to {MAX_NAME_LEN} lowercase \
                     letters, digits or underscores",
                    cue.on, cue.sound
                ));
            }
            if !is_volume(cue.volume) {
                return Err(format!(
                    "audio cue for {:?}: volume must be between 0 and 1",
                    cue.on
                ));
            }
            if self.cues[..index].iter().any(|other| other.on == cue.on) {
                return Err(format!("audio has more than one cue for {:?}", cue.on));
            }
        }
        Ok(())
    }

    /// The cue for `event`, if it has one. An event with no cue is silent, not an error.
    pub fn cue_for(&self, event: GameEvent) -> Option<&Cue> {
        self.cues.iter().find(|cue| cue.on == event)
    }

    /// Every distinct sound name the cues use, in the order they first appear.
    pub fn sound_names(&self) -> Vec<&str> {
        let mut names: Vec<&str> = Vec::new();
        for cue in &self.cues {
            if !names.contains(&cue.sound.as_str()) {
                names.push(&cue.sound);
            }
        }
        names
    }

    /// The sounds to start for `events`, oldest first: one per event that has a cue, at the
    /// cue's volume times the master volume.
    pub fn plan(&self, events: impl IntoIterator<Item = GameEvent>) -> Vec<Play<'_>> {
        self.plan_scaled(events, 1.0)
    }

    /// Like `plan`, with the player's own volume (`Settings::volume_factor`, 0.0 to 1.0)
    /// multiplied onto this config's master volume. A non-finite `level` counts as 1.
    pub fn plan_scaled(
        &self,
        events: impl IntoIterator<Item = GameEvent>,
        level: f32,
    ) -> Vec<Play<'_>> {
        let level = if level.is_finite() {
            level.clamp(0.0, 1.0)
        } else {
            1.0
        };
        events
            .into_iter()
            .filter_map(|event| self.cue_for(event))
            .map(|cue| Play {
                sound: &cue.sound,
                volume: (cue.volume * self.master_volume * level).clamp(0.0, 1.0),
            })
            .collect()
    }
}

fn is_volume(value: f32) -> bool {
    value.is_finite() && (0.0..=1.0).contains(&value)
}

/// True for 1 to `MAX_NAME_LEN` lowercase ASCII letters, digits or underscores, so a name can
/// never reach outside the sound folder.
pub fn is_valid_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= MAX_NAME_LEN
        && name
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_')
}

/// The file for sound `name` in `dir`: `<name>.wav`, else `<name>.ogg`. `None` when neither
/// exists (the sound stays silent), or when `name` is not a valid sound name.
pub fn find_sound_file(dir: &Path, name: &str) -> Option<PathBuf> {
    if !is_valid_name(name) {
        return None;
    }
    find_file(dir, name)
}

/// `<stem>.wav`, else `<stem>.ogg`, in `dir`. The caller has checked the sound name.
fn find_file(dir: &Path, stem: &str) -> Option<PathBuf> {
    EXTENSIONS
        .iter()
        .map(|extension| dir.join(format!("{stem}.{extension}")))
        .find(|path| path.is_file())
}

/// Cheap check that `bytes` start like a WAV or Ogg file, so obviously wrong files are
/// refused with a reason before the audio backend, which stops the game on data it cannot
/// read, sees them.
pub fn check_format(bytes: &[u8]) -> Result<(), &'static str> {
    if bytes.is_empty() {
        return Err("the file is empty");
    }
    let is_wav = bytes.len() >= 12 && &bytes[..4] == b"RIFF" && &bytes[8..12] == b"WAVE";
    let is_ogg = bytes.starts_with(b"OggS");
    if is_wav || is_ogg {
        Ok(())
    } else {
        Err("it is not a WAV or Ogg Vorbis file")
    }
}

#[cfg(test)]
mod tests;
