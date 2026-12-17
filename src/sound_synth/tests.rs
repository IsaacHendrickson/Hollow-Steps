use super::*;
use crate::sound::SoundConfig;

/// Loudest sample the limiter allows.
const LOUDEST: i32 = (CEILING * i16::MAX as f32) as i32;

fn peak(samples: &[i16]) -> i32 {
    samples
        .iter()
        .map(|&sample| i32::from(sample).abs())
        .max()
        .unwrap_or(0)
}

fn sign_changes(samples: &[i16]) -> usize {
    samples
        .windows(2)
        .filter(|pair| (pair[0] < 0) != (pair[1] < 0))
        .count()
}

fn u16_at(bytes: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([bytes[at], bytes[at + 1]])
}

fn u32_at(bytes: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]])
}

#[test]
fn there_is_one_recipe_for_every_default_sound() {
    let mut recipes: Vec<&str> = RECIPES.iter().map(|(name, _)| *name).collect();
    let config = SoundConfig::default();
    let mut used = config.sound_names();
    recipes.sort_unstable();
    used.sort_unstable();
    assert_eq!(recipes, used);
}

#[test]
fn each_sound_is_as_long_as_its_last_layer_and_within_its_limit() {
    for (name, layers) in RECIPES {
        let samples = render(layers);
        let expected = layers
            .iter()
            .map(|layer| frames(layer.at) + frames(layer.seconds))
            .max()
            .unwrap();
        assert_eq!(samples.len(), expected, "{name}");
        let limit = if name == "boss_defeated" { 1.5 } else { 0.6 };
        assert!(!samples.is_empty(), "{name}");
        assert!(samples.len() <= frames(limit), "{name} is too long");
    }
}

#[test]
fn a_length_in_seconds_becomes_that_many_samples() {
    let half_second = layer(Sine, 0.25, 0.5, 440.0, 440.0, 0.0, 0.5);
    assert_eq!(render(&[half_second]).len(), 16_538);
}

#[test]
fn every_sound_is_audible_and_below_full_scale() {
    for (name, layers) in RECIPES {
        let loudest = peak(&render(layers));
        assert!(loudest > 3_000, "{name} is nearly silent: {loudest}");
        assert!(loudest <= LOUDEST, "{name} clips: {loudest}");
    }
}

#[test]
fn the_limiter_holds_a_far_too_loud_mix_under_the_ceiling() {
    let loud = [layer(Square, 0.0, 0.1, 200.0, 200.0, 0.0, 40.0); 3];
    assert_eq!(peak(&render(&loud)), LOUDEST);
    assert_eq!(limit(0.5), 0.5);
    assert_eq!(limit(-0.5), -0.5);
    assert!(limit(-9.0) >= -CEILING);
}

#[test]
fn two_calls_give_identical_bytes_and_no_two_sounds_match() {
    let mut seen: Vec<Vec<u8>> = Vec::new();
    for (name, layers) in RECIPES {
        let bytes = wav_bytes(&render(layers));
        assert_eq!(bytes, wav_bytes(&render(layers)), "{name}");
        assert!(!seen.contains(&bytes), "{name} repeats another sound");
        seen.push(bytes);
    }
}

#[test]
fn a_sweep_changes_pitch_in_its_own_direction() {
    for (from, to) in [(200.0, 800.0), (800.0, 200.0)] {
        let samples = render(&[layer(Sine, 0.0, 0.4, from, to, 0.0, 0.5)]);
        let (start, end) = samples.split_at(samples.len() / 2);
        assert_eq!(sign_changes(end) > sign_changes(start), to > from);
    }
}

#[test]
fn the_envelope_rises_from_silence_and_ends_in_silence() {
    assert_eq!(envelope(0, 100, 10), 0.0);
    assert_eq!(envelope(10, 100, 10), 1.0);
    assert_eq!(envelope(99, 100, 10), 0.0);
    assert_eq!(envelope(100, 100, 10), 0.0);
    assert_eq!(envelope(0, 0, 10), 0.0);
    // An attack longer than the sound still stays within 0 to 1.
    assert!((0..5).all(|frame| (0.0..=1.0).contains(&envelope(frame, 5, 50))));
}

#[test]
fn the_wav_header_describes_the_samples() {
    let samples = [0, 1, -1, i16::MAX, i16::MIN];
    let bytes = wav_bytes(&samples);
    assert_eq!(bytes.len(), 44 + 10);
    assert_eq!(&bytes[0..4], b"RIFF");
    assert_eq!(u32_at(&bytes, 4) as usize, bytes.len() - 8);
    assert_eq!(&bytes[8..16], b"WAVEfmt ");
    assert_eq!(u32_at(&bytes, 16), 16);
    assert_eq!(u16_at(&bytes, 20), 1, "PCM");
    assert_eq!(u16_at(&bytes, 22), 1, "mono");
    assert_eq!(u32_at(&bytes, 24), 22_050);
    assert_eq!(u32_at(&bytes, 28), 44_100, "bytes per second");
    assert_eq!(u16_at(&bytes, 32), 2, "bytes per sample frame");
    assert_eq!(u16_at(&bytes, 34), 16, "bits");
    assert_eq!(&bytes[36..40], b"data");
    assert_eq!(u32_at(&bytes, 40), 10);
    assert_eq!(&bytes[44..50], &[0, 0, 1, 0, 0xFF, 0xFF]);
    assert_eq!(crate::sound::check_format(&bytes), Ok(()));
}

#[test]
fn silent_input_stays_silent() {
    for wave in [Sine, Square, Triangle, Noise] {
        let samples = render(&[layer(wave, 0.0, 0.1, 440.0, 440.0, 0.01, 0.0)]);
        assert_eq!(samples.len(), 2_205);
        assert_eq!(peak(&samples), 0, "{wave:?}");
    }
}

#[test]
fn a_zero_length_or_nonsense_request_is_safe() {
    assert!(render(&[]).is_empty());
    for seconds in [0.0, -1.0, f32::NAN, f32::INFINITY] {
        let samples = render(&[layer(Sine, 0.0, seconds, 440.0, 440.0, 0.01, 0.5)]);
        assert!(samples.is_empty(), "{seconds}");
    }
    let nonsense = layer(Noise, f32::NAN, 0.01, f32::NAN, -5.0, f32::NAN, f32::NAN);
    assert_eq!(peak(&render(&[nonsense])), 0);
    let empty = wav_bytes(&[]);
    assert_eq!(empty.len(), 44);
    assert_eq!(u32_at(&empty, 40), 0);
}
