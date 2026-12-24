//! The looks of the puzzle pieces as pure draw lists: no window, nothing fixed to the screen.
use super::*;
use hollow_steps::puzzle::LAST_SWITCH;

const SIZES: [(f32, f32); 5] = [
    (8.0, 8.0),
    (24.0, 24.0),
    (32.0, 64.0),
    (64.0, 16.0),
    (200.0, 320.0),
];

fn rect(width: f32, height: f32) -> Rect {
    Rect::new(100.0, 50.0, width, height)
}

fn dest(draw: &Draw) -> Rect {
    let (Draw::Piece { dest, .. } | Draw::Fill { dest, .. }) = draw;
    *dest
}

fn assert_inside(list: &[Draw], rect: Rect, what: &str) {
    let slack = 0.01;
    for draw in list {
        let at = dest(draw);
        assert!(
            at.x >= rect.x - slack
                && at.y >= rect.y - slack
                && at.right() <= rect.right() + slack
                && at.bottom() <= rect.bottom() + slack,
            "{what}: {draw:?} leaves {rect:?}"
        );
    }
}

fn cracks(list: &[Draw]) -> usize {
    list.iter()
        .filter(|d| matches!(d, Draw::Piece { sheet: "crack", .. }))
        .count()
}

#[test]
fn a_wall_has_one_crack_for_each_hit_it_has_left() {
    for remaining in 0..=9 {
        let list = breakable_draws(rect(32.0, 64.0), remaining);
        assert_eq!(cracks(&list), usize::from(remaining), "{remaining} left");
    }
}

#[test]
fn a_cracked_wall_looks_different_for_each_number_of_hits_left() {
    let looks: Vec<_> = (1..=9)
        .map(|remaining| breakable_draws(rect(32.0, 64.0), remaining))
        .collect();
    for (i, a) in looks.iter().enumerate() {
        for b in &looks[i + 1..] {
            assert_ne!(a, b);
        }
    }
}

#[test]
fn every_piece_is_drawn_inside_its_own_rectangle_at_any_size() {
    for (width, height) in SIZES {
        let at = rect(width, height);
        assert_inside(&breakable_draws(at, 9), at, "wall");
        for on in [false, true] {
            assert_inside(&switch_draws(at, 8, on, 0.4), at, "switch");
        }
        assert_inside(&barrier_draws(at, 3), at, "barrier");
        assert_inside(&mover_draws(at), at, "mover");
    }
}

#[test]
fn a_switch_looks_different_on_and_off_and_pulses_only_while_off() {
    let at = rect(24.0, 24.0);
    assert_ne!(
        switch_draws(at, 2, false, 0.0),
        switch_draws(at, 2, true, 0.0)
    );
    assert_ne!(
        switch_draws(at, 2, false, 0.0),
        switch_draws(at, 2, false, 0.4)
    );
    assert_eq!(
        switch_draws(at, 2, true, 0.0),
        switch_draws(at, 2, true, 0.4)
    );
}

#[test]
fn each_switch_number_has_its_own_tint_and_a_barrier_wears_its_switchs() {
    let tints: Vec<_> = (FIRST_SWITCH..=LAST_SWITCH).map(switch_tint).collect();
    for (i, a) in tints.iter().enumerate() {
        for b in &tints[i + 1..] {
            assert_ne!(a, b);
        }
    }
    let wears = |list: &[Draw], id: u8| {
        let wanted = switch_tint(id);
        list.iter()
            .any(|d| matches!(d, Draw::Piece { tint, .. } if *tint == wanted))
    };
    let at = rect(24.0, 96.0);
    for id in FIRST_SWITCH..=LAST_SWITCH {
        assert!(wears(&barrier_draws(at, id), id), "barrier {id}");
        assert!(wears(&switch_draws(at, id, true, 0.0), id), "switch {id}");
    }
    assert!(!wears(&barrier_draws(at, 2), 3));
}

#[test]
fn a_wider_barrier_has_more_posts() {
    let wide = barrier_draws(rect(80.0, 96.0), 1);
    let narrow = barrier_draws(rect(16.0, 96.0), 1);
    assert!(wide.len() > narrow.len());
}

#[test]
fn a_switch_number_outside_the_range_still_draws_something() {
    for id in [0, 9, 255] {
        let at = rect(24.0, 24.0);
        assert!(!switch_draws(at, id, true, 0.0).is_empty());
        assert!(!barrier_draws(at, id).is_empty());
    }
}

fn counting(left: f32) -> CrumblePhase {
    CrumblePhase::Counting { left }
}

fn stage(list: &[Draw]) -> usize {
    match list.first() {
        Some(Draw::Piece { frame, .. }) => *frame,
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_crumbling_platform_is_drawn_inside_its_rectangle_at_any_size_before_it_shakes() {
    for (width, height) in SIZES {
        let at = rect(width, height);
        for phase in [CrumblePhase::Ready, counting(0.5)] {
            assert_inside(&crumble_draws(at, 1.0, phase), at, "crumble");
        }
    }
}

#[test]
fn its_cracks_open_further_as_the_countdown_runs() {
    let at = rect(64.0, 16.0);
    let stages: Vec<usize> = [1.0, 0.75, 0.5, 0.25, 0.0]
        .into_iter()
        .map(|left| stage(&crumble_draws(at, 1.0, counting(left))))
        .collect();
    assert_eq!(stages, [0, 1, 2, 3, 4]);
    assert_eq!(stage(&crumble_draws(at, 1.0, CrumblePhase::Ready)), 0);
}

#[test]
fn it_shakes_only_in_the_last_quarter_and_only_a_little() {
    let at = rect(64.0, 16.0);
    let edge = |left| dest(&crumble_draws(at, 1.0, counting(left))[0]).x - at.x;
    for left in [1.0, 0.6, 0.3] {
        assert_eq!(edge(left), 0.0, "{left} s left");
    }
    let edges: Vec<f32> = [0.2, 0.175, 0.15, 0.125, 0.1]
        .into_iter()
        .map(edge)
        .collect();
    assert!(
        edges.iter().all(|e| e.abs() > 0.0 && e.abs() <= SHAKE_MAX),
        "{edges:?}"
    );
    assert!(
        edges.iter().any(|e| *e > 0.0) && edges.iter().any(|e| *e < 0.0),
        "both ways: {edges:?}"
    );
}

#[test]
fn a_gone_platform_is_a_gap() {
    let gone = CrumblePhase::Gone { left: 1.0 };
    assert!(crumble_draws(rect(64.0, 16.0), 1.0, gone).is_empty());
}

#[test]
fn a_moving_platform_has_two_rails_and_a_stop_at_each_end_of_its_path() {
    let list = rail_draws((20.0, 40.0), (220.0, 40.0));
    let ys: Vec<f32> = list.iter().map(|d| dest(d).center().y).collect();
    assert!(ys.contains(&44.0) && ys.contains(&36.0));
    let stops = list.iter().filter(|d| dest(d).w == RAIL_STOP).count();
    assert_eq!(stops, 2);
    assert!(rail_draws((20.0, 40.0), (20.0, 40.0)).is_empty());
}
