//! Synthesized sounds: short recipes turned into 16-bit mono PCM.
//!
//! Pure: no files and no clock. `examples/make_sounds.rs` writes what this returns into
//! `assets/audio/`. A sound is a few `Layer`s mixed together, so changing one line of its
//! recipe changes it. See `docs/audio.md`.

use std::f32::consts::TAU;

/// Samples per second of every sound.
pub const SAMPLE_RATE: u32 = 22_050;
/// Latest a layer may start, and longest it may last, so a typo cannot ask for a huge buffer.
const MAX_SECONDS: f32 = 10.0;
/// Peaks up to this are left alone by the limiter.
const KNEE: f32 = 0.75;
/// No limited sample is louder than this, so nothing reaches full scale.
pub const CEILING: f32 = 0.98;
/// The noise generator starts here for every sound, so a recipe always gives the same samples.
const NOISE_SEED: u32 = 0x5EED_1E55;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wave {
    Sine,
    Square,
    Triangle,
    /// White noise through a band filter; the layer's pitch is the filter's upper cutoff.
    Noise,
}

/// One voice of a sound.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layer {
    pub wave: Wave,
    /// Seconds after the sound starts.
    pub at: f32,
    pub seconds: f32,
    /// Pitch at the start and at the end of the layer, swept evenly by ear.
    pub from_hz: f32,
    pub to_hz: f32,
    /// Seconds to reach `level`; the rest of the layer decays to silence.
    pub attack: f32,
    /// Peak level, 1.0 being full scale.
    pub level: f32,
}

const fn layer(
    wave: Wave,
    at: f32,
    seconds: f32,
    from_hz: f32,
    to_hz: f32,
    attack: f32,
    level: f32,
) -> Layer {
    Layer {
        wave,
        at,
        seconds,
        from_hz,
        to_hz,
        attack,
        level,
    }
}

use Wave::{Noise, Sine, Square, Triangle};

// Every line: wave, start, length, from Hz, to Hz, attack, level (times are in seconds).

/// A rising sweep.
const JUMP: &[Layer] = &[layer(Triangle, 0.0, 0.16, 250.0, 700.0, 0.01, 0.55)];

/// A low thud with a little dust.
const LAND: &[Layer] = &[
    layer(Sine, 0.0, 0.12, 180.0, 60.0, 0.003, 0.55),
    layer(Noise, 0.0, 0.06, 700.0, 300.0, 0.002, 0.45),
];

/// A whoosh that swells and opens up, over a faint rising hum.
const DASH: &[Layer] = &[
    layer(Noise, 0.0, 0.28, 600.0, 4500.0, 0.11, 0.9),
    layer(Sine, 0.0, 0.28, 180.0, 420.0, 0.11, 0.15),
];

/// A short, bright whoosh that closes down.
const SWING: &[Layer] = &[layer(Noise, 0.0, 0.11, 6500.0, 1400.0, 0.03, 0.8)];

/// A hard, short crack.
const HIT: &[Layer] = &[
    layer(Square, 0.0, 0.08, 340.0, 130.0, 0.002, 0.4),
    layer(Noise, 0.0, 0.04, 3500.0, 1500.0, 0.001, 0.9),
];

/// Three falling steps, the last one crumbling into noise.
const ENEMY_DIE: &[Layer] = &[
    layer(Square, 0.0, 0.08, 660.0, 620.0, 0.004, 0.3),
    layer(Square, 0.08, 0.08, 440.0, 410.0, 0.004, 0.3),
    layer(Square, 0.16, 0.2, 290.0, 130.0, 0.004, 0.3),
    layer(Noise, 0.16, 0.2, 2500.0, 500.0, 0.01, 0.5),
];

/// A falling buzz (two squares slightly out of tune) with a noisy start.
const HURT: &[Layer] = &[
    layer(Square, 0.0, 0.34, 300.0, 85.0, 0.004, 0.32),
    layer(Square, 0.0, 0.34, 321.0, 91.0, 0.004, 0.25),
    layer(Noise, 0.0, 0.18, 1800.0, 600.0, 0.002, 0.7),
];

/// Two short high notes, a fifth apart.
const COIN: &[Layer] = &[
    layer(Triangle, 0.0, 0.07, 1320.0, 1320.0, 0.004, 0.45),
    layer(Triangle, 0.08, 0.14, 1980.0, 1980.0, 0.004, 0.45),
];

/// Three soft bell notes climbing.
const PICKUP: &[Layer] = &[
    layer(Sine, 0.0, 0.14, 523.25, 523.25, 0.005, 0.55),
    layer(Sine, 0.09, 0.14, 698.46, 698.46, 0.005, 0.55),
    layer(Sine, 0.18, 0.24, 880.0, 880.0, 0.005, 0.55),
];

/// A quiet swell of two low notes.
const ROOM_ENTER: &[Layer] = &[
    layer(Sine, 0.0, 0.45, 196.0, 220.0, 0.18, 0.3),
    layer(Sine, 0.0, 0.45, 294.0, 330.0, 0.18, 0.22),
];

/// A major chord built from the bottom up, over a low drone.
const BOSS_DEFEATED: &[Layer] = &[
    layer(Triangle, 0.0, 1.4, 261.63, 261.63, 0.02, 0.32),
    layer(Triangle, 0.16, 1.24, 329.63, 329.63, 0.02, 0.3),
    layer(Triangle, 0.32, 1.08, 392.0, 392.0, 0.02, 0.28),
    layer(Triangle, 0.48, 0.92, 523.25, 523.25, 0.02, 0.32),
    layer(Square, 0.48, 0.92, 130.81, 130.81, 0.02, 0.1),
];

/// Every sound the game ships, by the name `data/audio.ron` uses.
pub const RECIPES: [(&str, &[Layer]); 11] = [
    ("jump", JUMP),
    ("land", LAND),
    ("dash", DASH),
    ("swing", SWING),
    ("hit", HIT),
    ("enemy_die", ENEMY_DIE),
    ("hurt", HURT),
    ("coin", COIN),
    ("pickup", PICKUP),
    ("room_enter", ROOM_ENTER),
    ("boss_defeated", BOSS_DEFEATED),
];

/// Mixes `layers` into one limited 16-bit mono sound, as long as the layer that ends last.
pub fn render(layers: &[Layer]) -> Vec<i16> {
    let end = |layer: &Layer| frames(layer.at) + frames(layer.seconds);
    let mut mix = vec![0.0; layers.iter().map(end).max().unwrap_or(0)];
    let mut noise = NoiseSource(NOISE_SEED);
    for layer in layers {
        add_layer(&mut mix[frames(layer.at)..end(layer)], layer, &mut noise);
    }
    mix.into_iter()
        .map(|sample| (limit(sample) * f32::from(i16::MAX)) as i16)
        .collect()
}

/// A mono 16-bit PCM WAV file at `SAMPLE_RATE`: the 44-byte RIFF header, then the samples.
pub fn wav_bytes(samples: &[i16]) -> Vec<u8> {
    const CHANNELS: u16 = 1;
    const BITS: u16 = 16;
    const BLOCK: u16 = CHANNELS * (BITS / 8);
    let data = samples.len() as u32 * u32::from(BLOCK);

    let mut bytes = Vec::with_capacity(44 + data as usize);
    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&(36 + data).to_le_bytes());
    bytes.extend_from_slice(b"WAVEfmt ");
    bytes.extend_from_slice(&16u32.to_le_bytes()); // size of the format block
    bytes.extend_from_slice(&1u16.to_le_bytes()); // plain PCM
    bytes.extend_from_slice(&CHANNELS.to_le_bytes());
    bytes.extend_from_slice(&SAMPLE_RATE.to_le_bytes());
    bytes.extend_from_slice(&(SAMPLE_RATE * u32::from(BLOCK)).to_le_bytes());
    bytes.extend_from_slice(&BLOCK.to_le_bytes());
    bytes.extend_from_slice(&BITS.to_le_bytes());
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&data.to_le_bytes());
    for sample in samples {
        bytes.extend_from_slice(&sample.to_le_bytes());
    }
    bytes
}

/// Seconds as a whole number of samples; nothing for a negative or non-finite time.
fn frames(seconds: f32) -> usize {
    if !seconds.is_finite() {
        return 0;
    }
    (seconds.clamp(0.0, MAX_SECONDS) * SAMPLE_RATE as f32).round() as usize
}

/// Adds one layer into `out`, which is exactly the layer's length.
fn add_layer(out: &mut [f32], layer: &Layer, noise: &mut NoiseSource) {
    let total = out.len();
    let attack = frames(layer.attack);
    let level = if layer.level.is_finite() {
        layer.level
    } else {
        0.0
    };
    // `max` then `min` also turns a NaN pitch into a safe one.
    let nyquist = SAMPLE_RATE as f32 / 2.0;
    let from = layer.from_hz.max(1.0).min(nyquist);
    let ratio = layer.to_hz.max(1.0).min(nyquist) / from;

    let mut phase = 0.0;
    let (mut upper, mut lower) = (0.0, 0.0);
    for (frame, sample) in out.iter_mut().enumerate() {
        let hz = from * ratio.powf(frame as f32 / total as f32);
        let value = match layer.wave {
            Wave::Sine => (phase * TAU).sin(),
            Wave::Square if phase < 0.5 => 1.0,
            Wave::Square => -1.0,
            Wave::Triangle => 1.0 - 4.0 * ((phase + 0.25).fract() - 0.5).abs(),
            Wave::Noise => {
                // Two one-pole low-passes; their difference keeps the band between them.
                let white = noise.next();
                upper += smoothing(hz) * (white - upper);
                lower += smoothing(hz / 4.0) * (white - lower);
                upper - lower
            }
        };
        phase = (phase + hz / SAMPLE_RATE as f32).fract();
        *sample += value * envelope(frame, total, attack) * level;
    }
}

/// Attack-decay gain for sample `frame` of `total`: a straight rise over `attack` samples,
/// then a curved fall that reaches zero on the last sample.
fn envelope(frame: usize, total: usize, attack: usize) -> f32 {
    if frame >= total {
        return 0.0;
    }
    let attack = attack.min(total - 1);
    if frame < attack {
        return frame as f32 / attack as f32;
    }
    let decay = total - 1 - attack;
    if decay == 0 {
        return 1.0;
    }
    let left = (total - 1 - frame) as f32 / decay as f32;
    left * left
}

/// How far a one-pole low-pass at `cutoff_hz` moves toward its input each sample.
fn smoothing(cutoff_hz: f32) -> f32 {
    1.0 - (-TAU * cutoff_hz / SAMPLE_RATE as f32).exp()
}

/// Gentle limiter: quiet samples pass unchanged, louder ones bend toward `CEILING`.
fn limit(sample: f32) -> f32 {
    let size = sample.abs();
    if size <= KNEE {
        return sample;
    }
    let room = CEILING - KNEE;
    sample.signum() * (KNEE + room * ((size - KNEE) / room).tanh())
}

/// Small xorshift generator for white noise from -1.0 to 1.0.
struct NoiseSource(u32);

impl NoiseSource {
    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 as f32 / u32::MAX as f32) * 2.0 - 1.0
    }
}

#[cfg(test)]
mod tests;
