//! Loads sound files and plays them with Macroquad's audio.
//!
//! A sound with numbered takes plays one of them each time, and a cue with a pitch spread
//! has a lower and a higher copy of each 16-bit WAV to choose from (`hollow_steps::sound`).
//!
//! With the `audio` cargo feature this plays real sound. Without it the bank is empty and
//! plays nothing (Macroquad's stub would print a warning on every sound), except for one
//! line at load time if sound files are present, so a missing feature is never a mystery.

use std::path::Path;

use hollow_steps::sound::{self, SoundConfig, Spreads, Varied};

#[cfg(feature = "audio")]
pub use with_audio::SoundBank;
#[cfg(not(feature = "audio"))]
pub use without_audio::SoundBank;

#[cfg(feature = "audio")]
mod with_audio {
    use std::collections::HashMap;
    use std::future::Future;
    use std::panic::{catch_unwind, AssertUnwindSafe};
    use std::task::{Context, Poll, Waker};

    use hollow_steps::sound::{Pitch, TakePicker};
    use macroquad::audio::{load_sound_from_bytes, play_sound, PlaySoundParams, Sound};

    use super::*;

    /// The sounds that were found and loaded, by sound name.
    #[derive(Default)]
    pub struct SoundBank {
        sounds: HashMap<String, Takes>,
    }

    /// What one sound plays: at least one loaded file, and which of them is next.
    struct Takes {
        files: Vec<Take>,
        picker: TakePicker,
    }

    /// One file, loaded as it is and, for a 16-bit WAV that needs them, at two other pitches.
    struct Take {
        normal: Sound,
        lower: Option<Sound>,
        higher: Option<Sound>,
    }

    impl Take {
        fn at(&self, pitch: Pitch) -> &Sound {
            let copy = match pitch {
                Pitch::Lower => &self.lower,
                Pitch::Normal => &None,
                Pitch::Higher => &self.higher,
            };
            copy.as_ref().unwrap_or(&self.normal)
        }
    }

    impl SoundBank {
        /// Loads every sound `config` names from `dir`: its takes, or its plain file. A name
        /// with no file is skipped silently; a file that cannot be used is skipped with a
        /// line on stderr saying why.
        pub fn load(config: &SoundConfig, spreads: &Spreads, dir: &Path) -> Self {
            let mut sounds = HashMap::new();
            for (seed, name) in (0..).zip(config.sound_names()) {
                let spread = spreads.pitch_for_sound(config, name);
                let files = sound::load_takes(dir, name, |path| load_file(name, path, spread));
                if !files.is_empty() {
                    let picker = TakePicker::new(seed);
                    sounds.insert(name.to_owned(), Takes { files, picker });
                }
            }
            Self { sounds }
        }

        /// Starts each sound in `plays` that was loaded.
        pub fn play(&mut self, plays: &[Varied<'_>]) {
            for Varied { play, pitch } in plays {
                if let Some(takes) = self.sounds.get_mut(play.sound) {
                    let take = takes.picker.pick(takes.files.len());
                    play_sound(
                        takes.files[take].at(*pitch),
                        PlaySoundParams {
                            looped: false,
                            volume: play.volume,
                        },
                    );
                }
            }
        }
    }

    fn load_file(name: &str, path: &Path, pitch_spread: f32) -> Option<Take> {
        let loaded = std::fs::read(path)
            .map_err(|error| error.to_string())
            .and_then(|bytes| {
                sound::check_format(&bytes).map_err(str::to_owned)?;
                load_guarded(&bytes).map(|normal| (bytes, normal))
            });
        let (bytes, normal) = loaded
            .map_err(|reason| eprintln!("sound {name}: {}: {reason}", path.display()))
            .ok()?;
        let copy = |factor: f32| {
            let repitched = sound::repitch_wav(&bytes, factor)?;
            load_guarded(&repitched).ok()
        };
        let varies = pitch_spread > 0.0;
        Some(Take {
            lower: varies.then(|| copy(1.0 - pitch_spread)).flatten(),
            higher: varies.then(|| copy(1.0 + pitch_spread)).flatten(),
            normal,
        })
    }

    /// Loads one sound without letting a file the backend cannot decode stop the game: the
    /// backend panics on data it cannot read, so the call is made under `catch_unwind`.
    /// Loading finishes on its first poll on desktop, so no executor is needed.
    fn load_guarded(bytes: &[u8]) -> Result<Sound, String> {
        let mut load = std::pin::pin!(load_sound_from_bytes(bytes));
        let mut context = Context::from_waker(Waker::noop());
        match catch_unwind(AssertUnwindSafe(|| load.as_mut().poll(&mut context))) {
            Ok(Poll::Ready(Ok(sound))) => Ok(sound),
            Ok(Poll::Ready(Err(error))) => Err(error.to_string()),
            Ok(Poll::Pending) => Err("the audio backend was not ready".to_owned()),
            Err(_) => Err(
                "the audio backend could not decode it (use 16-bit PCM WAV or Ogg Vorbis, \
                 mono or stereo)"
                    .to_owned(),
            ),
        }
    }
}

#[cfg(not(feature = "audio"))]
mod without_audio {
    use super::*;

    /// Always empty: this build has no audio.
    #[derive(Default)]
    pub struct SoundBank;

    impl SoundBank {
        pub fn load(config: &SoundConfig, _spreads: &Spreads, dir: &Path) -> Self {
            if config
                .sound_names()
                .into_iter()
                .any(|name| !sound::load_takes(dir, name, |_| Some(())).is_empty())
            {
                eprintln!(
                    "sound files found in {}, but this build has no audio: \
                     run with `cargo run --features audio`",
                    dir.display()
                );
            }
            Self
        }

        pub fn play(&mut self, _plays: &[Varied<'_>]) {}
    }
}
