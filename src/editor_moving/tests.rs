use super::*;
use crate::room::test_rooms;

/// The first sample room: 960 wide, floor at 460, spawn at (180, 436), no platforms.
fn draft() -> RoomDraft {
    let [room, _, _] = test_rooms();
    RoomDraft::new_room(&RoomLayout::from_room(&room))
}

fn with_one() -> RoomDraft {
    let mut draft = draft();
    draft.add_mover().unwrap();
    draft
}

fn ends(draft: &RoomDraft) -> ((f32, f32), (f32, f32)) {
    let piece = &draft.layout.movers[0];
    ((piece.rect.0, piece.rect.1), piece.to)
}

#[test]
fn a_new_one_stands_on_the_floor_right_of_the_spawn_and_the_next_is_clear_of_it() {
    let mut draft = draft();
    assert_eq!(draft.add_mover().unwrap(), Selection::Mover(0));
    assert_eq!(draft.add_mover().unwrap(), Selection::Mover(1));
    let first = &draft.layout.movers[0];
    assert_eq!(first.rect, (212.0, 444.0, 64.0, 16.0));
    assert_eq!(first.to, (340.0, 444.0));
    assert_eq!((first.speed, first.pause_seconds), (80.0, 0.5));
    let second = draft.layout.movers[1].rect();
    assert!(!first.sweeps_over(second), "{second:?}");
    draft.layout.validate_geometry().unwrap();
}

#[test]
fn it_goes_left_when_the_right_has_no_room_and_says_why_when_neither_has() {
    let mut draft = draft();
    draft.layout.terrain = vec![(212.0, 440.0, 748.0, 20.0)];
    draft.add_mover().unwrap();
    assert_eq!(ends(&draft), ((84.0, 444.0), (0.0, 444.0)));

    draft.layout.movers.clear();
    draft.layout.terrain.push((0.0, 440.0, 148.0, 20.0));
    let before = draft.clone();
    let error = draft.add_mover().unwrap_err();
    assert!(error.contains("moving platform"), "{error}");
    assert_eq!(draft, before);
}

#[test]
fn dragging_it_takes_the_whole_path_and_keeps_both_ends_inside() {
    let mut draft = with_one();
    draft.layout.move_mover(0, Vec2::new(500.0, 300.0)).unwrap();
    assert_eq!(ends(&draft), ((468.0, 292.0), (596.0, 292.0)));
    // The far end is 128 to the right, so the start stops that much short of the right wall.
    draft
        .layout
        .move_mover(0, Vec2::new(5000.0, -500.0))
        .unwrap();
    assert_eq!(ends(&draft), ((768.0, 0.0), (896.0, 0.0)));
    assert!(draft
        .layout
        .move_mover(0, Vec2::new(f32::NAN, 0.0))
        .is_err());
    assert!(draft.layout.move_mover(1, Vec2::ZERO).is_err());
}

#[test]
fn dragging_the_far_end_leaves_the_start() {
    let mut draft = with_one();
    draft
        .layout
        .move_mover_end(0, Vec2::new(244.0, 208.0))
        .unwrap();
    assert_eq!(ends(&draft), ((212.0, 444.0), (212.0, 200.0)));
    draft
        .layout
        .move_mover_end(0, Vec2::new(5000.0, -5000.0))
        .unwrap();
    assert_eq!(draft.layout.movers[0].to, (896.0, 0.0));
    assert!(draft.layout.move_mover_end(1, Vec2::ZERO).is_err());
}

#[test]
fn a_new_size_keeps_the_path_and_the_speed_and_pause_are_set() {
    let mut draft = with_one();
    let wanted = MoverFields {
        width: 96.0,
        height: 24.0,
        speed: 300.0,
        pause_seconds: 3.0,
    };
    draft.set_mover_fields(0, wanted).unwrap();
    assert_eq!(draft.mover_fields(0), Some(wanted));
    assert_eq!(ends(&draft), ((196.0, 436.0), (324.0, 436.0)));
}

#[test]
fn a_refused_value_changes_nothing() {
    let mut draft = with_one();
    let before = draft.clone();
    let fields = draft.mover_fields(0).unwrap();
    for bad in [
        MoverFields {
            speed: 10.0,
            ..fields
        },
        MoverFields {
            pause_seconds: 9.0,
            ..fields
        },
        MoverFields {
            width: 4.0,
            ..fields
        },
        // As wide as the room: the path no longer fits.
        MoverFields {
            width: 960.0,
            ..fields
        },
    ] {
        assert!(draft.set_mover_fields(0, bad).is_err(), "{bad:?}");
        assert_eq!(draft, before);
    }
    assert!(draft.set_mover_fields(1, fields).is_err());
}

#[test]
fn delete_takes_it_out_and_the_label_says_its_speed() {
    let mut draft = with_one();
    assert_eq!(
        draft.marker_label(Selection::Mover(0)),
        Some("80px/s".into())
    );
    let (from, far) = draft.mover_path(0).unwrap();
    assert_eq!(from, Vec2::new(244.0, 452.0));
    assert_eq!(far, Rect::new(340.0, 444.0, 64.0, 16.0));
    draft.delete(Selection::Mover(0)).unwrap();
    assert!(draft.layout.movers.is_empty());
    assert!(draft.delete(Selection::Mover(0)).is_err());
    assert_eq!(draft.marker_label(Selection::Mover(0)), None);
}
