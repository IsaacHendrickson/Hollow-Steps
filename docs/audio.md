## Sound hooks: design note

`GameEvent`s drive sound the same way they drive particles. `src/sound.rs` is pure: it
maps events to sound names (`data/audio.ron`, validated; an `assets/audio.ron` replaces it
whole), checks volumes and names, finds `assets/audio/<name>.wav` or `.ogg` (or numbered
takes), and turns a batch of events into a list of sounds to start. `src/effects/sound_bank.rs` loads the
files and plays them with Macroquad. A cue whose file is missing plays nothing, so the
game runs with no sound files.

### How to hear it

    sudo apt-get install -y libasound2-dev   # Linux only, once
    cargo run --features audio

The `audio` feature stays off by default: on Linux it links the system ALSA library, which
the default build, the tests and CI do not otherwise need (details below). A default build
is silent and prints one line saying that it found the sound files but has no audio.

F5 in the running game reloads the sound files and the mapping (not while the room editor is
open). So after changing a recipe, run `cargo run --example make_sounds`, then press F5.

### The shipped sounds

The eleven `.wav` files in `assets/audio/` are synthesized from the recipes in
`src/sound_synth.rs` (22,050 Hz, 16-bit, mono) and written by `examples/make_sounds.rs`. A
recipe is a list of layers, one line each: wave (sine, square, triangle or noise), start,
length, pitch at the start and end, attack and level. The pitch sweeps evenly by ear. Each
layer rises in a straight line over its attack and then decays in a curve to silence. Noise
comes from a generator with a fixed seed, filtered to the band between the pitch and a
quarter of it. The layers are added, and a limiter leaves peaks up to 0.75 of full scale
alone and keeps louder ones under 0.98, so nothing clips. `data/audio.ron` still sets how
loud each event plays.

| Sound | Seconds | How it is built |
|---|---|---|
| `jump` | 0.16 | triangle sweeping up, 250 to 700 Hz |
| `land` | 0.12 | sine thud falling 180 to 60 Hz, with a little dull noise |
| `dash` | 0.28 | noise swelling and opening (600 to 4500 Hz) over a faint rising sine |
| `swing` | 0.11 | bright noise closing down, 6500 to 1400 Hz |
| `hit` | 0.08 | square falling 340 to 130 Hz, with a 0.04 s noise crack |
| `enemy_die` | 0.36 | three square steps (660, 440, then 290 to 130 Hz), noise under the last |
| `hurt` | 0.34 | two squares slightly out of tune falling about 300 to 90 Hz, noisy start |
| `coin` | 0.22 | two short triangle notes, 1320 then 1980 Hz |
| `pickup` | 0.42 | three sine notes climbing: 523, 698, 880 Hz |
| `room_enter` | 0.45 | slow swell of two sines, 196 to 220 Hz and 294 to 330 Hz |
| `boss_defeated` | 1.40 | triangle chord C E G C entering 0.16 s apart, low square under the top |

Known limits: there are no footsteps, ambience or music, and pitch variation needs 16-bit
PCM WAV.

### Takes and variation

- **Takes** (`src/sound/takes.rs`). `<name>_1` to `<name>_8` replace `<name>` while at least one
  of them loads. A seeded `TakePicker` per sound never picks the same take twice running. A
  sound name that itself ends in `_1` to `_8` would also count as another sound's take.
- **Spreads** (`src/sound/variation.rs`). A cue's `volume_spread` scales each play by a random
  factor within that fraction, held to 0 to 1. With a `pitch_spread`, each play picks the
  lower, normal or higher copy. Both default to 0, which plays exactly as the cue says, and
  `data/audio.ron` sets 0.1 and 0.05 on the frequent action sounds. The random numbers come
  from a fixed seed, never the clock.
- **Pitched copies** (`src/sound/wav.rs`). Macroquad's `PlaySoundParams` has only `looped` and
  `volume`, but quad-snd 0.2.8 resamples every file to 44.1 kHz (`load_samples_from_file` in
  its `mixer.rs`). So at load time each 16-bit PCM WAV is copied twice with the sample rate
  and byte rate in its `fmt ` chunk scaled, which changes pitch and speed together. Other
  formats have no copies. Cues sharing a sound get copies at the widest of their spreads.

### Decision: audio is an opt-in cargo feature

Macroquad's `audio` feature is off in this project (Macroquad's own default), and without
it `macroquad::audio` is a stub that prints a warning on every play. Real playback needs
`macroquad/audio`, exposed here as the project feature `audio`:

    cargo run --features audio

It is not on by default because of what turning it on does (checked against Macroquad
0.4.16 and quad-snd 0.2.8):

- **Linux linking.** quad-snd links the system ALSA library (`-lasound`). `cargo check` and
  `cargo clippy --all-features` do not link and work without it, but `cargo build` and
  every test binary need `libasound2-dev` once the feature is on. The default build, the
  tests and CI need no Linux dev packages today (see `room-editor-design.md` and `ci.yml`), and
  this keeps that true.
- **Eleven extra crates** in `Cargo.lock` (quad-snd, quad-alsa-sys, audrey, hound, lewton,
  ogg, dasp_sample, dasp_frame, smallvec 0.6, maybe-uninit, audir-sles). All are
  Macroquad's own optional audio dependencies; none are new third-party authors.
- **No sound device.** On Linux the backend's audio thread panics when it cannot open a
  PCM device. The game keeps running (the thread dies, later plays print "Audio thread
  died"), but there is no sound.
- **Bad files.** The backend `unwrap`s and `assert`s on data it cannot decode (not
  WAV/Ogg, more than two channels), which would stop the game. The sound bank checks the
  file header first (`sound::check_format`) and loads under `catch_unwind`, so a bad file
  is skipped with a line on stderr instead.

Without the feature the sound bank is empty and plays nothing; if sound files exist (they
ship now) it prints one line saying the build has no audio.

### The player's volume setting

`settings.ron` has a `master_volume` (0 to 100, `docs/settings.md`). `main.rs` passes its
factor to `effects.handle`, which uses `SoundConfig::plan_varied`, built on `plan_scaled`:
each cue's volume is its own volume times the `master_volume` of `audio.ron` times that
level (then varied by its `volume_spread`), so 0 plays every cue at volume 0. The plan is the same with the `audio` feature off.

### Making sound the default later

Change `Cargo.toml` to `default = ["audio"]` under `[features]`, and add
`sudo apt-get install -y libasound2-dev` before the build step of the Linux job in
`.github/workflows/ci.yml`. Update the "no Linux dev packages" statements in
`room-editor-design.md` and the CI comment in the same change.
