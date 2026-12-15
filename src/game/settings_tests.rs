//! The settings through `GameState`: the file hook, saving, and what they change in play.
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use super::*;
use crate::feel::{FeelConfig, HitStopConfig, ShakeBurst, ShakeConfig};
use crate::settings::{self, Settings};

const DT: f32 = 1.0 / 128.0;

pub(super) fn test_game() -> GameState {
    GameState::try_new(&Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures"))
        .expect("fixed test assets must load")
}

/// A private empty config folder, removed afterwards.
pub(super) struct Config(PathBuf);

impl Config {
    pub(super) fn new() -> Self {
        static NEXT_ID: AtomicUsize = AtomicUsize::new(0);
        let path = std::env::temp_dir().join(format!(
            "hollow-steps-settings-link-{}-{}",
            std::process::id(),
            NEXT_ID.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    pub(super) fn file(&self) -> PathBuf {
        self.0.join(settings::FILE_NAME)
    }
}

impl Drop for Config {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn quiet() -> Settings {
    Settings {
        master_volume: 40,
        ..Settings::default()
    }
}

#[test]
fn a_new_game_has_the_default_settings_and_touches_no_file() {
    let mut game = test_game();
    assert_eq!(*game.settings(), Settings::default());
    game.set_settings(quiet()).unwrap();
    // With no file attached there is nowhere to write, and that is not an error.
    game.save_settings_if_changed();
    assert_eq!(game.take_settings_error(), None);
}

#[test]
fn the_file_is_read_and_a_change_is_written_back() {
    let config = Config::new();
    settings::save(&config.file(), &quiet()).unwrap();
    let mut game = test_game();
    game.use_settings_file(config.file()).unwrap();
    assert_eq!(*game.settings(), quiet());

    let changed = Settings {
        fullscreen: true,
        ..quiet()
    };
    game.set_settings(changed).unwrap();
    assert_eq!(settings::load(&config.file()).0, quiet(), "not yet written");
    game.save_settings_if_changed();
    assert_eq!(settings::load(&config.file()), (changed, None));
}

#[test]
fn nothing_is_written_when_nothing_changed() {
    let config = Config::new();
    let mut game = test_game();
    game.use_settings_file(config.file()).unwrap();
    game.set_settings(Settings::default()).unwrap();
    game.save_settings_if_changed();
    assert!(!config.file().exists());
}

#[test]
fn a_bad_file_is_reported_and_kept() {
    let config = Config::new();
    std::fs::write(config.file(), "nonsense").unwrap();
    let mut game = test_game();
    let error = game.use_settings_file(config.file()).unwrap_err();
    assert!(error.contains("settings.ron.bak"), "{error}");
    assert_eq!(*game.settings(), Settings::default());
    assert!(crate::config_file::backup_path(&config.file()).exists());
}

#[test]
fn settings_out_of_range_are_refused() {
    let mut game = test_game();
    let loud = Settings {
        master_volume: 200,
        ..Settings::default()
    };
    assert!(game.set_settings(loud).is_err());
    assert_eq!(*game.settings(), Settings::default());
}

#[test]
fn a_failed_save_keeps_the_settings_and_says_why_once() {
    let config = Config::new();
    // A file where the folder should be, so nothing can be written there.
    let blocker = config.file();
    std::fs::write(&blocker, "").unwrap();
    let mut game = test_game();
    game.settings_path = Some(blocker.join(settings::FILE_NAME));
    game.set_settings(quiet()).unwrap();
    game.save_settings_if_changed();
    let error = game.take_settings_error().expect("the save failed");
    assert!(error.starts_with("Settings not saved"), "{error}");
    assert_eq!(game.take_settings_error(), None);
    assert_eq!(*game.settings(), quiet());
}

/// A game in the middle of a shake.
fn shaking() -> GameState {
    let burst = ShakeBurst {
        amplitude: 8.0,
        secs: 64.0 * DT,
    };
    let mut game = test_game();
    game.feel = Feel::new(FeelConfig {
        hit_stop: HitStopConfig {
            enemy_hit_secs: 8.0 * DT,
            player_damaged_secs: 16.0 * DT,
        },
        shake: ShakeConfig {
            enemy_hit: burst,
            player_damaged: burst,
            frequency_hz: 16.0,
        },
    });
    game.feel.apply(&[GameEvent::PlayerDamaged]);
    game.feel.advance(4.0 * DT);
    assert_ne!(game.shake_offset(), Vec2::ZERO);
    game
}

#[test]
fn the_shake_percent_scales_the_offset_and_not_the_hit_stop() {
    let mut game = shaking();
    let full = game.shake_offset();
    let hit_stop = game.feel().hit_stop_remaining();
    for (percent, expected) in [(50, full * 0.5), (0, Vec2::ZERO), (100, full)] {
        game.set_settings(Settings {
            shake_percent: percent,
            ..Settings::default()
        })
        .unwrap();
        assert_eq!(game.shake_offset(), expected, "at {percent}%");
        assert_eq!(game.feel().hit_stop_remaining(), hit_stop);
    }
}
