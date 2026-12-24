use super::*;

const TEXT: &str = r#"(
    warning_overlay: 0.5,
    death_fade_from: 0.5,
    layer_blend: 1.0,
    default_backdrop: "plain",
    backdrops: {
        "plain": (top: "000000", middle: "646464", bottom: "c8c8c8", far: "000000", near: "ffffff"),
    },
)"#;

#[test]
fn the_sky_runs_top_to_middle_to_bottom() {
    let look = SceneLook::parse(TEXT).unwrap();
    let backdrop = look.backdrop("unknown");
    assert_eq!(backdrop.sky(-1.0), [0, 0, 0]);
    assert_eq!(backdrop.sky(0.25), [50, 50, 50]);
    assert_eq!(backdrop.sky(0.5), [100, 100, 100]);
    assert_eq!(backdrop.sky(1.0), [200, 200, 200]);
}

#[test]
fn solid_layers_take_the_palette_color_of_their_depth() {
    let look = SceneLook::parse(TEXT).unwrap();
    let backdrop = *look.backdrop("plain");
    let authored = (9, 9, 9, 255);
    assert_eq!(look.layer_color(&backdrop, authored, 0.0), (0, 0, 0, 255));
    assert_eq!(
        look.layer_color(&backdrop, authored, 1.0),
        (255, 255, 255, 255)
    );
}

#[test]
fn see_through_layers_keep_their_own_color() {
    let look = SceneLook::parse(TEXT).unwrap();
    let backdrop = *look.backdrop("plain");
    let authored = (9, 9, 9, 40);
    assert_eq!(look.layer_color(&backdrop, authored, 0.5), authored);
}

#[test]
fn a_death_fades_only_after_its_hold() {
    let look = SceneLook::parse(TEXT).unwrap();
    assert_eq!(look.death_alpha(0.0), 1.0);
    assert_eq!(look.death_alpha(0.5), 1.0);
    assert_eq!(look.death_alpha(0.75), 0.5);
    assert_eq!(look.death_alpha(1.0), 0.0);
}

#[test]
fn bad_values_are_refused_and_named() {
    for (from, to, message) in [
        (
            "warning_overlay: 0.5",
            "warning_overlay: 2.0",
            "warning_overlay",
        ),
        ("\"646464\"", "\"64646\"", "bad color"),
        (
            "default_backdrop: \"plain\"",
            "default_backdrop: \"x\"",
            "no backdrop",
        ),
    ] {
        let broken = TEXT.replace(from, to);
        assert_ne!(broken, TEXT);
        let error = SceneLook::parse(&broken).unwrap_err();
        assert!(error.contains(message), "{error}");
    }
}

#[test]
fn the_embedded_file_loads() {
    let look = SceneLook::default();
    assert_ne!(look.backdrop("cave"), look.backdrop("ruins"));
}

#[test]
fn lights_have_an_off_switch_and_bad_numbers_are_refused() {
    let shipped = include_str!("../../data/scene_look.ron");
    assert!(SceneLook::parse(shipped)
        .unwrap()
        .light("lantern")
        .is_some());
    let off = shipped.replace("enabled: true", "enabled: false");
    assert!(SceneLook::parse(&off).unwrap().light("lantern").is_none());
    let bad = shipped.replace("strength: 0.34", "strength: 3.0");
    assert!(SceneLook::parse(&bad).unwrap_err().contains("lantern"));
}
