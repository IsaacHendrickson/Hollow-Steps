//! What the files in the user's config folder (`keybinds.ron`, `profile.ron`, `settings.ron`)
//! share: the staged write, and keeping a file that cannot be used as `<name>.ron.bak`.

use std::path::{Path, PathBuf};

/// An error about `path`, with the path in front.
pub fn describe(path: &Path, error: impl std::fmt::Display) -> String {
    format!("{}: {error}", path.display())
}

/// Writes `text` to `path`, creating its folder, through a temporary file moved into place so a
/// failed write leaves the previous file untouched.
pub fn write(path: &Path, text: &str) -> Result<(), String> {
    if let Some(folder) = path
        .parent()
        .filter(|folder| !folder.as_os_str().is_empty())
    {
        std::fs::create_dir_all(folder).map_err(|error| describe(folder, error))?;
    }
    write_staged(path, text)
}

/// `write` for a file whose folder must already exist (the assets).
pub(crate) fn write_staged(path: &Path, text: &str) -> Result<(), String> {
    let temp = temp_path(path);
    let shown = |path: &Path, error: std::io::Error| {
        describe(&path.components().collect::<PathBuf>(), error)
    };
    let result = stage(&temp, text)
        .map_err(|(at_temp, error)| shown(if at_temp { &temp } else { path }, error))
        .and_then(|()| std::fs::rename(&temp, path).map_err(|error| shown(path, error)));
    if result.is_err() {
        let _ = std::fs::remove_file(&temp);
    }
    result
}

/// The temporary file a save of `path` is staged in.
pub(crate) fn temp_path(path: &Path) -> PathBuf {
    path.with_extension("ron.tmp")
}

/// Writes `text` to `temp` and flushes it to disk, replacing a stale temporary file. The error
/// says whether it came from clearing or creating `temp` (true) or from writing to it.
pub(crate) fn stage(temp: &Path, text: &str) -> Result<(), (bool, std::io::Error)> {
    use std::io::Write;
    match std::fs::remove_file(temp) {
        Ok(()) => (),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => (),
        Err(error) => return Err((true, error)),
    }
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(temp)
        .map_err(|error| (true, error))?;
    file.write_all(text.as_bytes())
        .and_then(|()| file.sync_all())
        .map_err(|error| (false, error))
}

/// Where a file that cannot be used is kept: `<name>.ron.bak` beside it.
pub fn backup_path(path: &Path) -> PathBuf {
    path.with_extension("ron.bak")
}

/// Moves the unusable file at `path` to its backup name (replacing an older backup) and builds
/// the message for the screen: `lead` says what was not loaded and what is used instead.
pub fn set_aside(path: &Path, lead: &str, reason: &str) -> String {
    let backup = backup_path(path);
    match std::fs::rename(path, &backup) {
        Ok(()) => format!(
            "{lead}: {reason}. The old file is kept as {}.",
            backup.display()
        ),
        Err(error) => format!(
            "{lead}: {reason}. It could not be moved aside: {}.",
            describe(&backup, error)
        ),
    }
}
