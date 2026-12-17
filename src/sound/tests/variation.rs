use super::*;
use crate::particles::Rng;

const VARIED: &str = r#"(
    master_volume: 1.0,
    cues: [
        (on: PlayerJumped, sound: "jump", volume: 0.6, volume_spread: 0.5, pitch_spread: 0.05),
        (on: EnemyHit, sound: "hit", volume: 1.0, volume_spread: 0.5, pitch_spread: 0.1),
        (on: EnemyDied, sound: "hit", volume: 0.4, pitch_spread: 0.02),
        (on: CoinCollected, sound: "coin", volume: 0.6),
    ],
)"#;

fn repeated(event: GameEvent, level: f32) -> Vec<(f32, Pitch)> {
    let (config, spreads) = SoundConfig::from_ron_varied(VARIED).unwrap();
    let mut random = Rng::new(5);
    config
        .plan_varied(&spreads, [event; 600], level, &mut random)
        .iter()
        .map(|varied| (varied.play.volume, varied.pitch))
        .collect()
}

#[test]
fn a_volume_spread_moves_each_play_within_the_spread_and_between_zero_and_one() {
    // 0.6 give or take half of it.
    let jumps = repeated(GameEvent::PlayerJumped, 1.0);
    assert!(jumps.iter().all(|(volume, _)| (0.3..=0.9).contains(volume)));
    assert!(jumps.iter().any(|(volume, _)| *volume < 0.4));
    assert!(jumps.iter().any(|(volume, _)| *volume > 0.8));
    // A full-volume cue can only get quieter: it is held at 1.
    let hits = repeated(GameEvent::EnemyHit, 1.0);
    assert!(hits.iter().all(|(volume, _)| (0.5..=1.0).contains(volume)));
    assert!(hits.iter().any(|(volume, _)| *volume == 1.0));
    // Muted stays muted.
    let muted = repeated(GameEvent::EnemyHit, 0.0);
    assert!(muted.iter().all(|(volume, _)| *volume == 0.0));
}

#[test]
fn a_pitch_spread_uses_all_three_pitches_and_no_spread_only_the_normal_one() {
    let jumps = repeated(GameEvent::PlayerJumped, 1.0);
    for pitch in [Pitch::Lower, Pitch::Normal, Pitch::Higher] {
        assert!(
            jumps.iter().any(|(_, picked)| *picked == pitch),
            "{pitch:?}"
        );
    }
    let coins = repeated(GameEvent::CoinCollected, 1.0);
    assert!(coins.iter().all(|play| *play == (0.6, Pitch::Normal)));
}

#[test]
fn zero_spreads_plan_exactly_what_plan_scaled_does() {
    // The fixture writes no spreads, like an older audio.ron.
    let (config, spreads) = SoundConfig::from_ron_varied(FIXTURE).unwrap();
    assert_eq!(
        spreads.for_event(GameEvent::PlayerJumped),
        Spread::default()
    );
    assert_eq!(spreads.for_event(GameEvent::RoomEntered), Spread::default());
    let events = [
        GameEvent::EnemyHit,
        GameEvent::RoomEntered,
        GameEvent::PlayerJumped,
    ];
    let mut random = Rng::new(9);
    let varied = config.plan_varied(&spreads, events, 0.7, &mut random);
    assert!(varied.iter().all(|varied| varied.pitch == Pitch::Normal));
    assert_eq!(
        varied.iter().map(|varied| varied.play).collect::<Vec<_>>(),
        config.plan_scaled(events, 0.7)
    );
    assert_eq!(random, Rng::new(9), "nothing was drawn");
}

#[test]
fn a_shared_sound_is_copied_at_its_widest_pitch_spread() {
    let (config, spreads) = SoundConfig::from_ron_varied(VARIED).unwrap();
    assert_eq!(spreads.pitch_for_sound(&config, "hit"), 0.1);
    assert_eq!(spreads.pitch_for_sound(&config, "coin"), 0.0);
    assert_eq!(spreads.pitch_for_sound(&config, "no_such_sound"), 0.0);
}

#[test]
fn spreads_must_be_within_their_limits() {
    let load = |field: &str, value: &str| {
        SoundConfig::from_ron_varied(&format!(
            r#"(master_volume: 1.0, cues: [(on: EnemyHit, sound: "a", volume: 1.0, {field}: {value})])"#
        ))
    };
    for (field, ends, bad) in [
        (
            "volume_spread",
            ["0.0", "0.5"],
            ["-0.1", "0.51", "NaN", "inf"],
        ),
        (
            "pitch_spread",
            ["0.0", "0.2"],
            ["-0.1", "0.21", "NaN", "inf"],
        ),
    ] {
        for value in ends {
            assert!(load(field, value).is_ok(), "{field} {value}");
        }
        for value in bad {
            let error = load(field, value).unwrap_err();
            assert!(error.contains(field), "{field} {value}: {error}");
        }
    }
}

// ---- pitched copies -------------------------------------------------------------------

fn chunk(id: &[u8; 4], body: &[u8]) -> Vec<u8> {
    let mut chunk = id.to_vec();
    chunk.extend((body.len() as u32).to_le_bytes());
    chunk.extend(body);
    if body.len() % 2 == 1 {
        chunk.push(0);
    }
    chunk
}

fn fmt_chunk(format: u16, rate: u32, bits: u16) -> Vec<u8> {
    let block_align = bits / 8;
    let mut body = format.to_le_bytes().to_vec();
    body.extend(1_u16.to_le_bytes()); // mono
    body.extend(rate.to_le_bytes());
    body.extend(rate.wrapping_mul(u32::from(block_align)).to_le_bytes());
    body.extend(block_align.to_le_bytes());
    body.extend(bits.to_le_bytes());
    chunk(b"fmt ", &body)
}

fn wav_of(chunks: &[Vec<u8>]) -> Vec<u8> {
    let body: Vec<u8> = chunks.concat();
    let mut wav = b"RIFF".to_vec();
    wav.extend((body.len() as u32 + 4).to_le_bytes());
    wav.extend(b"WAVE");
    wav.extend(body);
    wav
}

/// The sample rate and byte rate of the `fmt ` chunk that starts at `start`.
fn rates(wav: &[u8], start: usize) -> (u32, u32) {
    let at = |at: usize| u32::from_le_bytes(wav[at..at + 4].try_into().unwrap());
    (at(start + 12), at(start + 16))
}

#[test]
fn a_pitched_copy_changes_only_the_sample_rate_and_byte_rate() {
    let data = chunk(b"data", &[1, 2, 3, 4]);
    let wav = wav_of(&[fmt_chunk(1, 22_050, 16), data]);
    for (factor, rate) in [(1.2, 26_460), (0.8, 17_640)] {
        let copy = repitch_wav(&wav, factor).unwrap();
        assert_eq!(rates(&copy, 12), (rate, rate * 2), "{factor}");
        assert_eq!(copy.len(), wav.len());
        assert_eq!(&copy[..24], &wav[..24]);
        assert_eq!(&copy[32..], &wav[32..]);
    }
}

#[test]
fn the_fmt_chunk_is_found_after_other_chunks() {
    // An odd-sized chunk is followed by a padding byte.
    let junk = chunk(b"JUNK", &[7; 5]);
    let start = 12 + junk.len();
    let wav = wav_of(&[junk, fmt_chunk(1, 44_100, 16), chunk(b"data", &[0; 4])]);
    let copy = repitch_wav(&wav, 0.8).unwrap();
    assert_eq!(rates(&copy, start), (35_280, 70_560));
    assert_eq!(&copy[..start], &wav[..start]);
}

#[test]
fn anything_but_a_whole_16_bit_pcm_header_is_left_alone() {
    let data = chunk(b"data", &[0; 4]);
    for (format, bits) in [(1, 8), (1, 24), (3, 32), (3, 16), (0xFFFE, 16)] {
        let wav = wav_of(&[fmt_chunk(format, 22_050, bits), data.clone()]);
        assert_eq!(repitch_wav(&wav, 1.1), None, "format {format}, {bits} bits");
    }
    let good = wav_of(&[fmt_chunk(1, 22_050, 16), data.clone()]);
    let fmt_end = 12 + fmt_chunk(1, 22_050, 16).len();
    for length in 0..=good.len() {
        let copy = repitch_wav(&good[..length], 1.1);
        assert_eq!(copy.is_some(), length >= fmt_end, "cut to {length} bytes");
    }
    // A chunk that claims to be far longer than the file.
    let mut huge = wav_of(&[chunk(b"JUNK", &[0; 4]), fmt_chunk(1, 22_050, 16)]);
    huge[16..20].copy_from_slice(&u32::MAX.to_le_bytes());
    assert_eq!(repitch_wav(&huge, 1.1), None);
    assert_eq!(repitch_wav(&wav_of(&[data]), 1.1), None, "no fmt chunk");
    assert_eq!(repitch_wav(b"OggS and then some more bytes", 1.1), None);
    // A rate that cannot be scaled.
    let fast = wav_of(&[fmt_chunk(1, u32::MAX, 16)]);
    assert_eq!(repitch_wav(&fast, 1.1), None);
    for factor in [0.0, -1.0, f32::NAN, f32::INFINITY] {
        assert_eq!(repitch_wav(&good, factor), None, "factor {factor}");
    }
}
