//! The player's settings: volume, fullscreen and screen shake, and the file they are saved in.
//!
//! Pure data and file handling, no window. `GameState` owns one (`game::settings_link`); the
//! front end applies the volume and fullscreen. The file is `settings.ron` in the user's config
//! folder next to `keybinds.ron` (`docs/settings.md`):
//!
//! ```text
//! (
//!     version: 1,
//!     master_volume: 100,
//!     fullscreen: false,
//!     shake_percent: 100,
//!     reduce_flashing: false,
//! )
//! ```
//!
//! A missing file means the defaults. A file that cannot be used (it does not parse, has an
//! unknown version or field, holds a value out of range, or cannot be read) is moved to
//! `settings.ron.bak`, replacing an older one, the defaults apply and the load says why.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::config_file::{self, describe};

pub const FILE_NAME: &str = "settings.ron";
/// The file format this game reads and writes.
pub const VERSION: u32 = 1;
/// The top of both percent settings; the bottom is 0.
pub const MAX_PERCENT: u32 = 100;
/// How far one press of Left or Right moves a slider; the mouse snaps to the same steps.
pub const PERCENT_STEP: u32 = 5;

/// A percent setting the Settings screen shows as a slider.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slider {
    Volume,
    ScreenShake,
}

/// What the player chose on the Settings screen, apart from the keys.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settings {
    /// 0 to 100 percent of the audio config's own master volume.
    pub master_volume: u32,
    pub fullscreen: bool,
    /// 0 to 100 percent of the screen shake of `feel`.
    pub shake_percent: u32,
    /// Holds flashes steady and leaves the bright ones out. Only the picture changes.
    pub reduce_flashing: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            master_volume: MAX_PERCENT,
            fullscreen: false,
            shake_percent: MAX_PERCENT,
            reduce_flashing: false,
        }
    }
}

/// The file's fields. Unknown fields are refused, so a typo is found instead of ignored.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    version: u32,
    master_volume: u32,
    fullscreen: bool,
    shake_percent: u32,
    /// Missing in files saved before the setting existed.
    #[serde(default)]
    reduce_flashing: bool,
}

/// Just the version, read first so a file from a newer game says "unknown version" rather than
/// "unknown field".
#[derive(Deserialize)]
struct Header {
    version: u32,
}

impl Settings {
    /// Refuses a percent over 100, naming the field.
    pub fn validate(&self) -> Result<(), String> {
        for (name, value) in [
            ("master_volume", self.master_volume),
            ("shake_percent", self.shake_percent),
        ] {
            if value > MAX_PERCENT {
                return Err(format!(
                    "{name} must be between 0 and {MAX_PERCENT}, not {value}"
                ));
            }
        }
        Ok(())
    }

    /// The value `slider` shows.
    pub fn percent(&self, slider: Slider) -> u32 {
        match slider {
            Slider::Volume => self.master_volume,
            Slider::ScreenShake => self.shake_percent,
        }
    }

    /// Sets the value of `slider`, stopping at 100.
    pub fn set_percent(&mut self, slider: Slider, percent: u32) {
        let value = percent.min(MAX_PERCENT);
        match slider {
            Slider::Volume => self.master_volume = value,
            Slider::ScreenShake => self.shake_percent = value,
        }
    }

    /// Moves `slider` by `steps` of `PERCENT_STEP` (negative is left), stopping at both ends.
    pub fn step_percent(&mut self, slider: Slider, steps: i32) {
        let change = i64::from(steps) * i64::from(PERCENT_STEP);
        let value = (i64::from(self.percent(slider)) + change).clamp(0, i64::from(MAX_PERCENT));
        self.set_percent(slider, value as u32);
    }

    /// The file text, in the pretty format the editors use.
    pub fn to_ron(&self) -> Result<String, String> {
        self.validate()?;
        crate::definition_editor::serialize(&File {
            version: VERSION,
            master_volume: self.master_volume,
            fullscreen: self.fullscreen,
            shake_percent: self.shake_percent,
            reduce_flashing: self.reduce_flashing,
        })
    }

    /// Reads the file text. An unknown version is an error, whatever else the text holds.
    pub fn from_ron(text: &str) -> Result<Self, String> {
        let header: Header = ron::from_str(text).map_err(|error| error.to_string())?;
        if header.version != VERSION {
            return Err(format!(
                "unknown settings version {} (this game reads version {VERSION})",
                header.version
            ));
        }
        let file: File = ron::from_str(text).map_err(|error| error.to_string())?;
        let settings = Self {
            master_volume: file.master_volume,
            fullscreen: file.fullscreen,
            shake_percent: file.shake_percent,
            reduce_flashing: file.reduce_flashing,
        };
        settings.validate()?;
        Ok(settings)
    }

    /// What every sound's volume is multiplied by, 0.0 to 1.0.
    pub fn volume_factor(&self) -> f32 {
        fraction(self.master_volume)
    }

    /// What the screen-shake offset is multiplied by, 0.0 to 1.0.
    pub fn shake_factor(&self) -> f32 {
        fraction(self.shake_percent)
    }
}

fn fraction(percent: u32) -> f32 {
    percent.min(MAX_PERCENT) as f32 / MAX_PERCENT as f32
}

/// Reads the settings at `path`. A missing file gives the defaults and no message. A file that
/// cannot be used is renamed to `settings.ron.bak` and gives the defaults and the reason, for
/// the front end to show.
pub fn load(path: &Path) -> (Settings, Option<String>) {
    let read = match std::fs::read_to_string(path) {
        Ok(text) => Settings::from_ron(&text),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return (Settings::default(), None);
        }
        Err(error) => Err(error.to_string()),
    };
    match read {
        Ok(settings) => (settings, None),
        Err(error) => (
            Settings::default(),
            Some(config_file::set_aside(
                path,
                "Settings not loaded, using the defaults",
                &describe(path, error),
            )),
        ),
    }
}

/// Writes the settings to `path`, creating its folder, through a temporary file moved into
/// place so a failed write leaves the previous file untouched.
pub fn save(path: &Path, settings: &Settings) -> Result<(), String> {
    config_file::write(path, &settings.to_ron()?)
}

/// Where this computer keeps the settings: beside the keybinds (`keybinds::default_dir`, so
/// `HOLLOW_STEPS_CONFIG` applies), or `None` when there is no config folder.
pub fn default_path() -> Option<PathBuf> {
    crate::keybinds::default_dir().map(|folder| folder.join(FILE_NAME))
}

#[cfg(test)]
mod tests;
