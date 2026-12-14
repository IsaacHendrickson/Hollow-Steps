//! The rules of a crumbling platform and of its file form. The room is the first sample room:
//! 960 wide, floor at y = 460, spawn at (180, 436). The body is the player's, 32 by 48.
use macroquad::math::Vec2;

use super::*;
use crate::puzzle::{BarrierPlacement, BreakablePlacement, RoomPuzzles, SwitchPlacement};
use crate::room::test_rooms;

const DT: f32 = 1.0 / 120.0;
const SIZE: Vec2 = PLAYER_BODY;
const LEDGE: (f32, f32, f32, f32) = (400.0, 360.0, 64.0, 16.0);
/// Feet on the ledge's top.
const ON: Vec2 = Vec2::new(432.0, 336.0);
/// Far from the ledge.
const AWAY: Vec2 = Vec2::new(100.0, 100.0);

fn placement(rect: (f32, f32, f32, f32), delay: f32, respawn: f32) -> CrumblePlacement {
    CrumblePlacement {
        rect,
        delay_seconds: delay,
        respawn_seconds: respawn,
    }
}

/// One ledge with a 0.5 s delay that stays gone for 2 s.
fn ledge() -> RoomCrumbles {
    RoomCrumbles::from_placements(&[placement(LEDGE, 0.5, 2.0)])
}

fn run(crumbles: &mut RoomCrumbles, ticks: u32, at: Vec2) {
    for _ in 0..ticks {
        crumbles.tick(DT, at, SIZE);
    }
}

fn solid(crumbles: &RoomCrumbles) -> bool {
    crumbles.standing().count() == 1
}

fn phase(crumbles: &RoomCrumbles) -> CrumblePhase {
    crumbles.pieces()[0].phase()
}

fn layout() -> RoomLayout {
    let mut layout = RoomLayout::from_room(&test_rooms()[0]);
    layout.terrain.clear();
    layout.hazards.clear();
    layout.clear_puzzles();
    layout.crumbles = vec![placement(LEDGE, 0.5, 2.0)];
    layout
}

#[test]
fn standing_starts_the_countdown_and_it_goes_after_exactly_the_delay() {
    let mut crumbles = ledge();
    run(&mut crumbles, 1, ON);
    assert_eq!(phase(&crumbles), CrumblePhase::Counting { left: 0.5 });
    run(&mut crumbles, 59, ON);
    assert!(solid(&crumbles), "one tick short of 0.5 s");
    run(&mut crumbles, 1, ON);
    assert!(!solid(&crumbles));
    assert!(matches!(phase(&crumbles), CrumblePhase::Gone { .. }));
}

#[test]
fn the_countdown_keeps_running_after_the_player_steps_off() {
    let mut crumbles = ledge();
    run(&mut crumbles, 1, ON);
    run(&mut crumbles, 60, AWAY);
    assert!(!solid(&crumbles));
}

#[test]
fn a_body_over_under_or_beside_it_does_not_start_it() {
    let mut crumbles = ledge();
    for (what, at) in [
        ("just above", Vec2::new(432.0, 335.0)),
        ("head on its underside", Vec2::new(432.0, 400.0)),
        ("against its left side", Vec2::new(384.0, 368.0)),
        ("its top, only edge to edge", Vec2::new(384.0, 336.0)),
    ] {
        run(&mut crumbles, 1, at);
        assert_eq!(phase(&crumbles), CrumblePhase::Ready, "{what}");
    }
}

#[test]
fn it_comes_back_after_the_respawn_time_and_a_second_stand_counts_again() {
    let mut crumbles = ledge();
    run(&mut crumbles, 61, ON);
    run(&mut crumbles, 239, AWAY);
    assert!(!solid(&crumbles), "one tick short of 2 s");
    run(&mut crumbles, 1, AWAY);
    assert_eq!(phase(&crumbles), CrumblePhase::Ready);

    run(&mut crumbles, 1, ON);
    assert_eq!(phase(&crumbles), CrumblePhase::Counting { left: 0.5 });
    run(&mut crumbles, 60, ON);
    assert!(!solid(&crumbles));
}

#[test]
fn it_does_not_come_back_around_a_player_in_its_space() {
    let mut crumbles = ledge();
    run(&mut crumbles, 61, ON);
    let inside = Vec2::new(432.0, 368.0);
    run(&mut crumbles, 600, inside);
    assert!(!solid(&crumbles), "held back");
    run(&mut crumbles, 1, AWAY);
    assert!(solid(&crumbles), "back as soon as they are out");
}

#[test]
fn a_zero_delta_starts_it_but_moves_no_time() {
    let mut crumbles = ledge();
    for _ in 0..1000 {
        crumbles.tick(0.0, ON, SIZE);
    }
    assert_eq!(phase(&crumbles), CrumblePhase::Counting { left: 0.5 });
}

#[test]
fn a_very_large_delta_takes_one_phase_at_a_time() {
    let mut crumbles = ledge();
    run(&mut crumbles, 1, ON);
    crumbles.tick(f32::MAX, AWAY, SIZE);
    assert_eq!(phase(&crumbles), CrumblePhase::Gone { left: 2.0 });
    crumbles.tick(f32::MAX, AWAY, SIZE);
    assert_eq!(phase(&crumbles), CrumblePhase::Ready);
}

#[test]
fn a_delta_that_is_not_a_time_counts_as_zero() {
    let mut crumbles = ledge();
    run(&mut crumbles, 1, ON);
    for delta in [f32::NAN, f32::INFINITY, -5.0] {
        crumbles.tick(delta, ON, SIZE);
        assert_eq!(
            phase(&crumbles),
            CrumblePhase::Counting { left: 0.5 },
            "{delta}"
        );
    }
}

#[test]
fn the_countdown_reads_from_0_to_1_and_a_reset_makes_it_ready() {
    let mut crumbles = ledge();
    assert_eq!(crumbles.pieces()[0].countdown(), None);
    run(&mut crumbles, 1, ON);
    assert_eq!(crumbles.pieces()[0].countdown(), Some(0.0));
    run(&mut crumbles, 30, ON);
    let half = crumbles.pieces()[0].countdown().unwrap();
    assert!((half - 0.5).abs() < 0.01, "{half}");
    run(&mut crumbles, 30, ON);
    assert_eq!(crumbles.pieces()[0].countdown(), None);
    crumbles.reset();
    assert_eq!(phase(&crumbles), CrumblePhase::Ready);
}

#[test]
fn a_gone_platform_leaves_the_collision_and_the_placements_stay_as_filed() {
    let layout = layout();
    let mut puzzles = RoomPuzzles::from_layout(&layout);
    let terrain = crate::terrain::Terrain::default();
    assert_eq!(puzzles.collision(&terrain).solids().len(), 1);
    for _ in 0..61 {
        puzzles.tick_crumbles(DT, ON, SIZE);
    }
    assert!(puzzles.collision(&terrain).solids().is_empty());
    assert_eq!(puzzles.crumble_placements(), layout.crumbles);
}

#[test]
fn a_layout_with_platforms_survives_ron_and_an_older_file_has_none() {
    let layout = layout();
    let text = ron::to_string(&layout).unwrap();
    assert!(text.contains("crumbles"), "{text}");
    assert_eq!(ron::from_str::<RoomLayout>(&text).unwrap(), layout);

    let mut none = layout;
    none.crumbles.clear();
    let text = ron::to_string(&none).unwrap();
    assert!(!text.contains("crumbles"), "not written when empty: {text}");
    assert_eq!(ron::from_str::<RoomLayout>(&text).unwrap().crumbles, []);
}

fn refused(edit: impl FnOnce(&mut RoomLayout)) -> String {
    let mut layout = layout();
    edit(&mut layout);
    layout.validate_geometry().expect_err("the layout is bad")
}

#[test]
fn the_times_and_the_rectangle_are_checked_at_their_limits() {
    layout().validate_geometry().unwrap();
    for (delay, respawn) in [(0.1, 0.5), (3.0, 10.0)] {
        let mut fine = layout();
        fine.crumbles = vec![placement(LEDGE, delay, respawn)];
        fine.validate_geometry().unwrap();
    }
    for delay in [0.09, 3.01, f32::NAN, f32::INFINITY] {
        let error = refused(|l| l.crumbles[0].delay_seconds = delay);
        assert!(error.contains("delay"), "{delay}: {error}");
    }
    for respawn in [0.49, 10.01, f32::NAN, f32::INFINITY] {
        let error = refused(|l| l.crumbles[0].respawn_seconds = respawn);
        assert!(error.contains("respawn"), "{respawn}: {error}");
    }
    for (rect, word) in [
        ((f32::NAN, 360.0, 64.0, 16.0), "finite"),
        ((400.0, 360.0, 7.0, 16.0), "at least"),
        ((400.0, 360.0, 64.0, 7.0), "at least"),
        ((940.0, 360.0, 64.0, 16.0), "inside the room"),
        ((400.0, -1.0, 64.0, 16.0), "inside the room"),
    ] {
        let error = refused(|l| l.crumbles[0].rect = rect);
        assert!(error.contains(word), "{rect:?}: {error}");
    }
}

#[test]
fn it_cannot_overlap_the_spawn_or_anything_solid() {
    let error = refused(|l| l.crumbles[0].rect = (160.0, 430.0, 64.0, 16.0));
    assert!(error.contains("spawn"), "{error}");

    let mut low_floor = layout();
    low_floor.floor_y = 440.0;
    low_floor.spawn = (180.0, 416.0);
    low_floor.exits.clear();
    low_floor.items.clear();
    low_floor.crumbles = vec![placement((400.0, 430.0, 64.0, 16.0), 0.5, 2.0)];
    let error = low_floor.validate_geometry().unwrap_err();
    assert!(error.contains("floor"), "{error}");

    let over = (430.0, 364.0, 64.0, 32.0);
    let error = refused(|l| l.terrain = vec![over]);
    assert!(error.contains("terrain"), "{error}");
    let error = refused(|l| {
        l.breakables = vec![BreakablePlacement {
            rect: over,
            hits: 1,
        }];
    });
    assert!(error.contains("breakable wall"), "{error}");
    let error = refused(|l| {
        l.switches = vec![SwitchPlacement {
            rect: (700.0, 436.0, 24.0, 24.0),
            id: 1,
        }];
        l.barriers = vec![BarrierPlacement {
            rect: over,
            switch: 1,
        }];
    });
    assert!(error.contains("barrier"), "{error}");

    // Touching is not overlapping, and two platforms may share space.
    let mut touching = layout();
    touching.terrain = vec![(464.0, 360.0, 64.0, 16.0)];
    touching.crumbles.push(touching.crumbles[0].clone());
    touching.validate_geometry().unwrap();
}

#[test]
fn an_arrival_must_not_be_inside_a_platform() {
    let layout = layout();
    let error = layout.validate_arrival((432.0, 368.0)).unwrap_err();
    assert!(error.contains("crumbling platform 0"), "{error}");
    layout.validate_arrival((432.0, 336.0)).unwrap();
}
