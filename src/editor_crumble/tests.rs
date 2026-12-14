use super::*;
use crate::room::test_rooms;

/// The first sample room: 960 wide, floor at 460, spawn at (180, 436), no platforms.
fn draft() -> RoomDraft {
    let [room, _, _] = test_rooms();
    RoomDraft::new_room(&RoomLayout::from_room(&room))
}

fn with_one() -> RoomDraft {
    let mut draft = draft();
    draft.add_crumble().unwrap();
    draft
}

#[test]
fn three_adds_make_a_row_on_the_floor_right_of_the_spawn() {
    let mut draft = draft();
    for index in 0..3 {
        assert_eq!(draft.add_crumble().unwrap(), Selection::Crumble(index));
    }
    let rects: Vec<_> = draft.layout.crumbles.iter().map(|p| p.rect).collect();
    assert_eq!(
        rects,
        [
            (212.0, 444.0, 64.0, 16.0),
            (276.0, 444.0, 64.0, 16.0),
            (340.0, 444.0, 64.0, 16.0),
        ]
    );
    let first = &draft.layout.crumbles[0];
    assert_eq!((first.delay_seconds, first.respawn_seconds), (0.5, 3.0));
    draft.layout.validate_geometry().unwrap();
}

#[test]
fn it_goes_left_when_the_right_has_no_room_and_says_why_when_neither_has() {
    let mut draft = draft();
    draft.layout.terrain = vec![(212.0, 440.0, 748.0, 20.0)];
    draft.add_crumble().unwrap();
    assert_eq!(draft.layout.crumbles[0].rect, (84.0, 444.0, 64.0, 16.0));

    draft.layout.crumbles.clear();
    draft.layout.terrain.push((0.0, 440.0, 148.0, 20.0));
    let before = draft.clone();
    let error = draft.add_crumble().unwrap_err();
    assert!(error.contains("crumbling platform"), "{error}");
    assert_eq!(draft, before);
}

#[test]
fn it_is_dragged_by_its_center_and_stays_inside_the_room() {
    let mut draft = with_one();
    draft
        .layout
        .move_crumble(0, Vec2::new(500.0, 300.0))
        .unwrap();
    assert_eq!(draft.layout.crumbles[0].rect, (468.0, 292.0, 64.0, 16.0));
    draft
        .layout
        .move_crumble(0, Vec2::new(-500.0, -500.0))
        .unwrap();
    assert_eq!(draft.layout.crumbles[0].rect, (0.0, 0.0, 64.0, 16.0));
    assert!(draft
        .layout
        .move_crumble(0, Vec2::new(f32::NAN, 0.0))
        .is_err());
    assert!(draft.layout.move_crumble(1, Vec2::ZERO).is_err());
}

#[test]
fn a_new_size_keeps_the_center_line_and_the_bottom_and_the_times_are_set() {
    let mut draft = with_one();
    let wanted = CrumbleFields {
        width: 96.0,
        height: 24.0,
        delay_seconds: 1.5,
        respawn_seconds: 10.0,
    };
    draft.set_crumble_fields(0, wanted).unwrap();
    assert_eq!(draft.layout.crumbles[0].rect, (196.0, 436.0, 96.0, 24.0));
    assert_eq!(draft.crumble_fields(0), Some(wanted));
}

#[test]
fn a_refused_value_leaves_the_draft_as_it_was() {
    let mut draft = with_one();
    let good = draft.crumble_fields(0).unwrap();
    let before = draft.clone();
    for bad in [
        CrumbleFields {
            delay_seconds: 0.0,
            ..good
        },
        CrumbleFields {
            respawn_seconds: 60.0,
            ..good
        },
        CrumbleFields { width: 2.0, ..good },
        // Wide and tall enough to reach into the player at the spawn.
        CrumbleFields {
            width: 200.0,
            height: 40.0,
            ..good
        },
    ] {
        assert!(draft.set_crumble_fields(0, bad).is_err(), "{bad:?}");
        assert_eq!(draft, before, "{bad:?}");
    }
    assert!(draft.set_crumble_fields(1, good).is_err());
    assert_eq!(draft.crumble_fields(1), None);
}

#[test]
fn delete_takes_out_only_the_selected_one() {
    let mut draft = with_one();
    draft.add_crumble().unwrap();
    draft.delete(Selection::Crumble(0)).unwrap();
    assert_eq!(draft.layout.crumbles.len(), 1);
    assert_eq!(draft.layout.crumbles[0].rect.0, 276.0);
    assert!(draft.delete(Selection::Crumble(1)).is_err());
}

#[test]
fn the_marker_says_both_times_shortly() {
    let mut draft = with_one();
    let selection = Selection::Crumble(0);
    assert_eq!(draft.marker_label(selection).unwrap(), "0.5/3s");
    let fields = draft.crumble_fields(0).unwrap();
    draft
        .set_crumble_fields(
            0,
            CrumbleFields {
                delay_seconds: 1.0,
                respawn_seconds: 2.5,
                ..fields
            },
        )
        .unwrap();
    assert_eq!(draft.marker_label(selection).unwrap(), "1/2.5s");
    assert_eq!(draft.marker_label(Selection::Crumble(1)), None);
}

#[test]
fn a_new_room_made_from_one_with_platforms_starts_without_them() {
    let template = with_one().layout;
    assert!(RoomDraft::new_room(&template).layout.crumbles.is_empty());
}
