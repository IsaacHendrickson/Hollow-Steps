//! How `GameState` owns the settings (`crate::settings`, `docs/settings.md`): the values in
//! effect and the file they are saved to, and the changes the pause menu's Settings screen
//! makes. A change applies at once and is saved when the screen is left. The screen shake is
//! scaled here (`shake_offset`); the front end applies the volume and fullscreen.

use std::path::PathBuf;

use macroquad::math::Vec2;

use super::GameState;
use crate::pause_menu::{setting_rects, slider_at, slider_percent, value_rect, PauseScreen};
use crate::settings::{self, Settings, Slider};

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

    /// The mouse over the Settings screen's sliders, in virtual-screen coordinates: a press on a
    /// track grabs it and sets the value, holding the button drags it wherever the mouse goes,
    /// and letting go releases it. Returns true while a slider has the mouse, so nothing else
    /// should react to it.
    pub fn pause_slider_pointer(
        &mut self,
        view: Vec2,
        point: Vec2,
        pressed: bool,
        held: bool,
    ) -> bool {
        let Some(screen) = self.pause_menu.screen() else {
            return false;
        };
        if pressed {
            self.pause_menu.release_slider();
            if let Some(slider) = slider_at(screen, view, point) {
                self.pause_menu.grab_slider(slider);
            }
        } else if !held {
            self.pause_menu.release_slider();
        }
        let Some(slider) = self.pause_menu.dragging() else {
            return false;
        };
        let row = setting_rects(screen, view)
            .into_iter()
            .find(|(item, _)| item.slider() == Some(slider));
        if let Some((_, row)) = row.filter(|_| point.x.is_finite()) {
            let percent = slider_percent(value_rect(row), point.x);
            self.change_settings(|settings| settings.set_percent(slider, percent));
        }
        true
    }

    /// Left or Right on a slider row.
    pub(super) fn step_setting(&mut self, slider: Slider, steps: i32) {
        self.change_settings(|settings| settings.step_percent(slider, steps));
    }

    pub(super) fn toggle_fullscreen(&mut self) {
        self.change_settings(|settings| settings.fullscreen = !settings.fullscreen);
    }

    pub(super) fn toggle_reduce_flashing(&mut self) {
        self.change_settings(|settings| settings.reduce_flashing = !settings.reduce_flashing);
    }

    /// Applies a change from the menu, which can only make valid settings.
    fn change_settings(&mut self, change: impl FnOnce(&mut Settings)) {
        let mut changed = self.settings;
        change(&mut changed);
        if changed != self.settings {
            self.settings = changed;
            self.settings_unsaved = true;
        }
    }

    /// Saves once the Settings screen has been left (or closed).
    pub(super) fn save_left_settings(&mut self) {
        if self.pause_menu.screen() != Some(PauseScreen::Settings) {
            self.save_settings_if_changed();
        }
    }

    /// Why the last save of the settings failed, once.
    pub fn take_settings_error(&mut self) -> Option<String> {
        self.settings_error.take()
    }
}
