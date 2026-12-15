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
    crate::tuning::write_staged(path, text)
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
