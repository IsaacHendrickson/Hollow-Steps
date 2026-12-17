use super::*;

/// The file names sound `name` would play, when every file loads.
fn loaded(dir: &TempDir, name: &str) -> Vec<String> {
    load_takes(&dir.0, name, |path| {
        Some(path.file_name().unwrap().to_string_lossy().into_owned())
    })
}

#[test]
fn without_takes_the_plain_file_plays_and_without_any_file_nothing() {
    let dir = TempDir::new();
    assert!(loaded(&dir, "swing").is_empty());
    dir.touch("swing.wav");
    assert_eq!(loaded(&dir, "swing"), ["swing.wav"]);
    assert!(find_takes(&dir.0, "swing").is_empty());
}

#[test]
fn takes_replace_the_plain_file_and_may_have_gaps() {
    let dir = TempDir::new();
    for name in ["swing.wav", "swing_8.wav", "swing_2.wav", "swing_5.ogg"] {
        dir.touch(name);
    }
    // Not takes: outside 1 to 8, padded, another sound or another format.
    for name in [
        "swing_0.wav",
        "swing_9.wav",
        "swing_03.wav",
        "swings_1.wav",
        "swing_4.mp3",
    ] {
        dir.touch(name);
    }
    assert_eq!(
        loaded(&dir, "swing"),
        ["swing_2.wav", "swing_5.ogg", "swing_8.wav"]
    );
}

#[test]
fn one_take_is_the_only_thing_that_plays() {
    let dir = TempDir::new();
    dir.touch("swing.wav");
    dir.touch("swing_3.ogg");
    assert_eq!(loaded(&dir, "swing"), ["swing_3.ogg"]);
    let mut picker = TakePicker::new(1);
    assert!((0..50).all(|_| picker.pick(1) == 0));
}

#[test]
fn a_wav_take_wins_over_an_ogg_take_of_the_same_number() {
    let dir = TempDir::new();
    dir.touch("swing_1.ogg");
    dir.touch("swing_1.wav");
    assert_eq!(loaded(&dir, "swing"), ["swing_1.wav"]);
}

#[test]
fn when_no_take_loads_the_plain_file_plays_instead() {
    let dir = TempDir::new();
    for name in ["swing.wav", "swing_1.wav", "swing_2.wav"] {
        dir.touch(name);
    }
    let plain_only = |path: &Path| path.ends_with("swing.wav").then_some("plain");
    assert_eq!(load_takes(&dir.0, "swing", plain_only), ["plain"]);
    // One good take is enough to keep the plain file quiet.
    let not_the_first = |path: &Path| (!path.ends_with("swing_1.wav")).then(|| path.to_owned());
    assert_eq!(
        load_takes(&dir.0, "swing", not_the_first),
        [dir.0.join("swing_2.wav")]
    );
}

#[test]
fn takes_are_found_for_the_longest_name_and_never_for_an_invalid_one() {
    let dir = TempDir::new();
    let long = "x".repeat(MAX_NAME_LEN);
    dir.touch(&format!("{long}_1.wav"));
    assert_eq!(find_takes(&dir.0, &long).len(), 1);
    let inner = dir.0.join("inner");
    std::fs::create_dir(&inner).unwrap();
    dir.touch("secret_1.wav");
    assert!(find_takes(&inner, "../secret").is_empty());
}

#[test]
fn a_take_never_repeats_straight_away_and_every_take_is_heard() {
    for count in 2..=MAX_TAKES as usize {
        let mut picker = TakePicker::new(7);
        let mut seen = vec![false; count];
        let mut last = usize::MAX;
        for _ in 0..1000 {
            let pick = picker.pick(count);
            assert!(pick < count, "{pick} of {count}");
            assert_ne!(pick, last, "of {count}");
            seen[pick] = true;
            last = pick;
        }
        assert!(seen.iter().all(|seen| *seen), "of {count}");
    }
}

#[test]
fn the_same_seed_gives_the_same_order() {
    let order = |seed| {
        let mut picker = TakePicker::new(seed);
        (0..64).map(|_| picker.pick(4)).collect::<Vec<_>>()
    };
    assert_eq!(order(3), order(3));
    assert_ne!(order(3), order(4));
}
