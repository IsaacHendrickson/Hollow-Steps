//! How `GameState` owns the settings (`crate::settings`, `docs/settings.md`): the values in
//! effect and the file they are saved to. The screen shake is scaled here (`shake_offset`); the
//! front end applies the volume and fullscreen.

use std::path::PathBuf;

use super::GameState;
use crate::settings::{self, Settings};

impl GameState {
    /// The settings in effect.
    pub fn settings(&self) -> &Settings {
        &self.settings
    }

    /// Reads the settings saved at `path` and saves later changes there. A missing file means
    /// the defaults. A file that cannot be used is moved to `settings.ron.bak`, the defaults
    /// apply and the reason comes back as the error, to show on screen.
    pub fn use_settings_file(&mut self, path: PathBuf) -> Result<(), String> {
        let (loaded, problem) = settings::load(&path);
        self.settings = loaded;
        self.settings_path = Some(path);
        self.settings_unsaved = false;
        problem.map_or(Ok(()), Err)
    }

    /// Puts new settings into effect at once. They are written by the next
    /// `save_settings_if_changed`. Invalid settings are refused and nothing changes.
    pub fn set_settings(&mut self, settings: Settings) -> Result<(), String> {
        settings.validate()?;
        if settings != self.settings {
            self.settings = settings;
            self.settings_unsaved = true;
        }
        Ok(())
    }

    /// Writes the settings if they changed since they were last read or written. A failed save
    /// keeps the change for this run, is tried again the next time, and leaves its reason for
    /// `take_settings_error`.
    pub fn save_settings_if_changed(&mut self) {
        let Some(path) = self
            .settings_path
            .as_ref()
            .filter(|_| self.settings_unsaved)
        else {
            return;
        };
        match settings::save(path, &self.settings) {
            Ok(()) => self.settings_unsaved = false,
            Err(error) => self.settings_error = Some(format!("Settings not saved: {error}")),
        }
    }

    /// Why the last save of the settings failed, once.
    pub fn take_settings_error(&mut self) -> Option<String> {
        self.settings_error.take()
    }
}
