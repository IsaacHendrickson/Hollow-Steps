//! Writes the game's sounds into `assets/audio/` (`docs/audio.md`). A dev tool, not part of the
//! game. It overwrites the `.wav` of every recipe in `src/sound_synth.rs`.
//!
//! ```text
//! cargo run --example make_sounds
//! ```
use std::path::Path;
use std::process::ExitCode;

use hollow_steps::sound::SOUND_DIR;
use hollow_steps::sound_synth::{render, wav_bytes, RECIPES};

fn main() -> ExitCode {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("assets")
        .join(SOUND_DIR);
    match write_all(&dir) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}

fn write_all(dir: &Path) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|error| format!("{}: {error}", dir.display()))?;
    let mut total = 0;
    for (name, layers) in RECIPES {
        let path = dir.join(format!("{name}.wav"));
        let bytes = wav_bytes(&render(layers));
        std::fs::write(&path, &bytes).map_err(|error| format!("{}: {error}", path.display()))?;
        println!("{name}.wav  {} bytes", bytes.len());
        total += bytes.len();
    }
    println!(
        "{} files, {total} bytes in {}",
        RECIPES.len(),
        dir.display()
    );
    Ok(())
}
