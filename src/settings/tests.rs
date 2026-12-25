use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use super::*;

struct TempDir(PathBuf);

impl TempDir {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let path = std::env::temp_dir().join(format!(
            "hollow-settings-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    fn file(&self) -> PathBuf {
        self.0.join(FILE_NAME)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn settings() -> Settings {
    Settings {
        master_volume: 35,
        fullscreen: true,
        shake_percent: 0,
        reduce_flashing: true,
    }
}

fn file_name(path: &Path) -> &str {
    path.file_name().and_then(|name| name.to_str()).unwrap()
}

fn text(version: u32, volume: &str, shake: &str, extra: &str) -> String {
    format!(
        "(version: {version}, master_volume: {volume}, fullscreen: false, \
         shake_percent: {shake}{extra})"
    )
}

#[test]
fn the_defaults_are_full_volume_full_shake_and_a_window() {
    let defaults = Settings::default();
    assert_eq!(
        (
            defaults.master_volume,
            defaults.fullscreen,
            defaults.shake_percent
        ),
        (100, false, 100)
    );
    assert_eq!(defaults.validate(), Ok(()));
}

#[test]
fn settings_survive_a_ron_round_trip_and_say_their_version() {
    let written = settings().to_ron().unwrap();
    assert!(written.contains("version: 1"));
    assert_eq!(Settings::from_ron(&written), Ok(settings()));
}

#[test]
fn saving_creates_the_folder_and_loading_gives_the_same_settings() {
    let dir = TempDir::new();
    let path = dir.0.join("new").join("folder").join(FILE_NAME);
    save(&path, &settings()).unwrap();
    assert_eq!(load(&path), (settings(), None));
    // A second save replaces the file.
    save(&path, &Settings::default()).unwrap();
    assert_eq!(load(&path), (Settings::default(), None));
}

#[test]
fn a_missing_file_is_the_defaults_with_no_message_and_nothing_written() {
    let dir = TempDir::new();
    assert_eq!(load(&dir.file()), (Settings::default(), None));
    assert!(!dir.file().exists());
    assert!(!config_file::backup_path(&dir.file()).exists());
}

#[test]
fn each_percent_takes_0_to_100_and_nothing_else() {
    for value in ["0", "1", "100"] {
        assert!(Settings::from_ron(&text(1, value, value, "")).is_ok());
    }
    for (volume, shake, field) in [
        ("101", "50", "master_volume"),
        ("50", "101", "shake_percent"),
    ] {
        let error = Settings::from_ron(&text(1, volume, shake, "")).unwrap_err();
        assert!(error.contains(field), "{error}");
    }
    for bad in ["-1", "2.5", "\"loud\""] {
        assert!(Settings::from_ron(&text(1, bad, "50", "")).is_err());
        assert!(Settings::from_ron(&text(1, "50", bad, "")).is_err());
    }
    // A value out of range is never written either.
    let loud = Settings {
        master_volume: 101,
        ..Settings::default()
    };
    let dir = TempDir::new();
    assert!(save(&dir.file(), &loud).is_err());
    assert!(!dir.file().exists());
}

#[test]
fn unknown_fields_missing_fields_and_unknown_versions_are_refused() {
    assert!(Settings::from_ron(&text(1, "50", "50", ", vsync: true")).is_err());
    assert!(Settings::from_ron("(version: 1, master_volume: 50)").is_err());
    let newer = Settings::from_ron(&text(2, "50", "50", ", vsync: true")).unwrap_err();
    assert!(newer.contains("unknown settings version 2"), "{newer}");
}

#[test]
fn a_bad_file_is_kept_as_bak_and_the_defaults_are_used() {
    for bad in [
        "not ron at all".to_owned(),
        text(1, "150", "50", ""),
        text(9, "50", "50", ""),
        text(1, "50", "50", ", vsync: true"),
    ] {
        let dir = TempDir::new();
        std::fs::write(dir.file(), &bad).unwrap();
        let backup = config_file::backup_path(&dir.file());
        std::fs::write(&backup, "an older backup").unwrap();
        let (loaded, problem) = load(&dir.file());
        assert_eq!(loaded, Settings::default());
        let problem = problem.expect("the reason is returned");
        assert!(problem.starts_with("Settings not loaded"), "{problem}");
        assert!(!dir.file().exists(), "the bad file was moved");
        assert_eq!(file_name(&backup), "settings.ron.bak");
        assert_eq!(std::fs::read_to_string(&backup).unwrap(), bad);
    }
}

#[test]
fn the_percents_become_multipliers_from_0_to_1() {
    let at = |percent| Settings {
        master_volume: percent,
        shake_percent: percent,
        ..Settings::default()
    };
    for (percent, factor) in [(0, 0.0), (5, 0.05), (50, 0.5), (100, 1.0), (400, 1.0)] {
        assert_eq!(at(percent).volume_factor(), factor);
        assert_eq!(at(percent).shake_factor(), factor);
    }
}

#[test]
fn a_file_saved_before_reduce_flashing_still_loads_with_it_off() {
    let loaded = Settings::from_ron(&text(VERSION, "35", "0", "")).unwrap();
    assert!(!loaded.reduce_flashing);
    let on = text(VERSION, "35", "0", ", reduce_flashing: true");
    assert!(Settings::from_ron(&on).unwrap().reduce_flashing);
}
