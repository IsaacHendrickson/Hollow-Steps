//! Path scripts for Spike Cellar (`assets/rooms/room_116.ron`), the key piece of the side rooms: a
//! door, three spike strips on the floor between stones of different heights, and a Key slot on
//! the lit plinth at the end. The replay ends at the first touch of a strip, so the proofs are
//! that the run to the slot and the way back through the door exist, that each crossing is as
//! roomy from one side as the other, and that a miss is never a trap. Like the other pieces'
//! scripts these name coordinates: a path needs them, and they are the room's own numbers.
use hollow_steps::editor::RoomLayout;
use hollow_steps::game::{VIEW_HEIGHT, VIEW_WIDTH};
use hollow_steps::hazard_look::{HazardFacing, HazardStyle};
use hollow_steps::item::Item;
use hollow_steps::piece::{PieceRole, SlotKind};
use macroquad::math::Vec2;

use crate::pieces_corridors::{arrival, piece, reach, stand};
use crate::pieces_side_rooms::{coins_taken, doors, BODY};
use crate::support::path::*;

const ROOM: u32 = 116;
const DOOR: usize = 0;
/// The stones between the strips, `(x, top, width)`: S1, S2 and the end plinth.
const STONES: [(f32, f32, f32); 3] = [
    (336.0, 492.0, 112.0),
    (608.0, 444.0, 112.0),
    (912.0, 460.0, 112.0),
];
/// The three spike strips, `(x, width)`, in the order of the run.
const PATCHES: [(f32, f32); 3] = [(224.0, 112.0), (448.0, 160.0), (720.0, 192.0)];
/// Where the Key slot lies and where a player stands to take it.
const SLOT: (f32, f32) = (984.0, 440.0);
/// Ticks of walking to each take-off, the first from the door, the others from the last landing.
const GO: [usize; 3] = [65, 15, 27];
/// The same on the way back, the first from the slot.
const BACK: [usize; 3] = [39, 45, 27];

/// Three full hops to the plinth, each a walk to the lip, a jump, a long run on and a rest to
/// settle, then a few steps on to the slot.
fn to_the_key(leads: [usize; 3]) -> PathScript {
    let mut steps = vec![];
    for lead in leads {
        steps.extend([run_right(lead), jump(120), run_right(120), wait(150)]);
    }
    steps.extend([run_right(24), wait(30)]);
    PathScript::new(steps)
}

/// The run back from the slot to the floor and through the door.
fn to_the_door(leads: [usize; 3]) -> PathScript {
    let mut steps = vec![];
    for lead in leads {
        steps.extend([run_left(lead), jump(120), run_left(120), wait(150)]);
    }
    steps.extend([run_left(60), wait(30)]);
    PathScript::new(steps)
}

fn at_the_key() -> Target {
    stand(SLOT.0 - 40.0, 424.0, 80.0, 24.0)
}

/// Where a player stands to begin the way back: on the plinth beside the slot.
fn slot_arrival() -> Arrival {
    Arrival::At(Vec2::new(SLOT.0, STONES[2].1 - 24.0))
}

#[test]
fn it_is_a_middle_piece_of_weight_three_with_one_door_port_and_one_key_slot() {
    let room = piece(ROOM);
    let mark = room.piece.expect("room_116 is a piece");
    assert_eq!(mark.role, PieceRole::Middle);
    assert_eq!(mark.weight, 3);
    assert_eq!(room.exits.len(), 1);
    assert_eq!(doors(&room), [DOOR]);
    assert!(room.exits[DOOR].locked_by.is_none());
    assert_eq!(room.slots.len(), 1);
    assert_eq!(room.slots[0].kind, SlotKind::Key);
    assert_eq!(room.slots[0].position, SLOT);
    // A piece holds no Key item: the generator puts the key in the slot.
    assert!(room.items.iter().all(|i| i.item == Item::AmberShard));
    assert!(room.gates.is_empty());
}

#[test]
fn it_is_about_one_view_and_has_no_enemy() {
    let room = piece(ROOM);
    assert!((0.9 * VIEW_WIDTH..=1.15 * VIEW_WIDTH).contains(&room.bounds.2));
    assert_eq!(room.bounds.3, VIEW_HEIGHT);
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("assets")
        .join("rooms")
        .join(format!("room_{ROOM}.ron"));
    let document = hollow_steps::editor_files::read_document(&path).expect("the room file");
    assert!(document.enemies.is_empty() && document.boss.is_none());
}

#[test]
fn the_hazard_is_one_kind_in_three_patches_with_stones_between() {
    let room = piece(ROOM);
    assert_eq!(room.hazards.len(), 3);
    assert!(room
        .hazards
        .iter()
        .all(|h| h.style == HazardStyle::Spikes && h.facing == HazardFacing::Up));
    let found: Vec<(f32, f32)> = room.hazards.iter().map(|h| (h.rect.0, h.rect.2)).collect();
    assert_eq!(found, PATCHES);
    // A stone (a safe spot) lies between each two patches and after the last, as wide as the
    // patch before it ends and the next begins.
    for (i, (x, _, w)) in STONES.iter().enumerate() {
        assert_eq!(
            *x,
            PATCHES[i].0 + PATCHES[i].1,
            "stone {i} follows patch {i}"
        );
        if let Some(next) = PATCHES.get(i + 1) {
            assert_eq!(x + w, next.0, "stone {i} ends where patch {} begins", i + 1);
        }
    }
}

#[test]
fn every_safe_spot_is_wide_enough_to_stand_on_and_the_strips_widen() {
    let room = piece(ROOM);
    // Three player widths at least, the start floor included.
    assert!(STONES.iter().all(|s| s.2 >= 96.0));
    assert!(PATCHES[0].0 >= 96.0, "the start floor");
    assert!(
        PATCHES.windows(2).all(|w| w[0].1 < w[1].1),
        "each strip wider than the last"
    );
    // Two or more height levels: the floor and three stones at three different heights.
    let mut tops: Vec<f32> = STONES.iter().map(|s| s.1).collect();
    tops.sort_by(f32::total_cmp);
    tops.dedup();
    assert_eq!(tops.len(), 3);
    assert!(room.floor_y > tops[2]);
}

#[test]
fn every_crossing_is_within_80_percent_of_the_plain_jump() {
    let reach = reach();
    let largest_gap = PATCHES.iter().map(|p| p.1).fold(0.0, f32::max);
    assert_eq!(largest_gap, 192.0);
    assert!(largest_gap <= 0.8 * reach.jump_distance);
    // Each rise between neighbouring safe spots (the floor is 540, the stones 492, 444, 460).
    let level = |i: usize| if i == 0 { 540.0 } else { STONES[i - 1].1 };
    let largest_rise = (1..4).map(|i| level(i - 1) - level(i)).fold(0.0, f32::max);
    assert_eq!(largest_rise, 48.0);
    assert!(largest_rise <= 0.8 * reach.jump_height);
}

#[test]
fn nothing_hurts_near_the_door_arrival() {
    let room = piece(ROOM);
    let Arrival::At(point) = arrival(&room, DOOR) else {
        unreachable!()
    };
    assert_eq!(point, Vec2::new(80.0, 516.0));
    let body_right = point.x + BODY.x / 2.0;
    for hazard in &room.hazards {
        assert!(
            hazard.rect.0 - body_right >= 2.0 * BODY.x,
            "{:?}",
            hazard.rect
        );
    }
    assert_eq!(room.spawn, (point.x, point.y), "the spawn is the arrival");
}

#[test]
fn a_walk_along_the_floor_without_a_jump_is_stopped_by_the_first_strip() {
    let room = piece(ROOM);
    let walk = PathScript::new([run_right(400)]);
    assert_blocked(&room, arrival(&room, DOOR), &walk, at_the_key());
    let played = replay(&room, arrival(&room, DOOR), &walk);
    assert_eq!(played.last().hazard, Some(0), "it touches the first strip");
}

#[test]
fn from_the_door_the_run_leads_to_the_key_slot() {
    let room = piece(ROOM);
    assert_reaches(&room, arrival(&room, DOOR), &to_the_key(GO), at_the_key());
    assert_reaches(&room, Arrival::Spawn, &to_the_key(GO), at_the_key());
}

#[test]
fn from_the_slot_the_run_leads_back_through_the_door() {
    let room = piece(ROOM);
    assert_reaches(
        &room,
        slot_arrival(),
        &to_the_door(BACK),
        Target::Exit(DOOR),
    );
}

/// How many take-off leads (ticks of walking before the jump) land the player safely on the
/// next safe spot when one hop is played alone from `start`: on the ground at `rest_y` with
/// the body's center between `x_range`, and never touching a strip.
fn hop_window(
    room: &RoomLayout,
    start: Vec2,
    right: bool,
    x_range: (f32, f32),
    rest_y: f32,
) -> usize {
    (0..200)
        .filter(|lead| {
            let (go, on) = if right {
                (run_right(*lead), run_right(120))
            } else {
                (run_left(*lead), run_left(120))
            };
            let script = PathScript::new([go, jump(120), on, wait(150)]);
            let end = replay(room, Arrival::At(start), &script).last().clone();
            end.hazard.is_none()
                && end.grounded
                && (end.position.y - rest_y).abs() < 1.0
                && (x_range.0..=x_range.1).contains(&end.position.x)
        })
        .count()
}

#[test]
fn every_crossing_has_a_roomy_window_and_the_same_one_from_both_directions() {
    let room = piece(ROOM);
    let on = |stone: usize| STONES[stone].1 - 24.0; // the body's center on a stone
    let span = |stone: usize| (STONES[stone].0, STONES[stone].0 + STONES[stone].2);
    let floor_span = (0.0, PATCHES[0].0);
    let mid = |stone: usize| STONES[stone].0 + STONES[stone].2 / 2.0;
    // Going: the door to S1, S1 to S2, S2 to the plinth; coming: the reverse of each.
    let going = [
        hop_window(&room, Vec2::new(80.0, 516.0), true, span(0), on(0)),
        hop_window(&room, Vec2::new(mid(0), on(0)), true, span(1), on(1)),
        hop_window(&room, Vec2::new(mid(1), on(1)), true, span(2), on(2)),
    ];
    let coming = [
        hop_window(&room, Vec2::new(SLOT.0, on(2)), false, span(1), on(1)),
        hop_window(&room, Vec2::new(mid(1), on(1)), false, span(0), on(0)),
        hop_window(&room, Vec2::new(mid(0), on(0)), false, floor_span, 516.0),
    ];
    // Each take-off can be anywhere in 35 ticks of walking (64 px) or more, either way...
    assert!(
        going.iter().chain(&coming).all(|w| *w >= 35),
        "{going:?} {coming:?}"
    );
    // ...and a crossing is as roomy one way as the other: neither direction is the harder.
    assert!(
        going[1].abs_diff(coming[1]) <= 10,
        "S1 and S2: {going:?} {coming:?}"
    );
    assert!(
        going[2].abs_diff(coming[0]) <= 10,
        "S2 and the plinth: {going:?} {coming:?}"
    );
    assert!(
        going[0].abs_diff(coming[2]) <= 10,
        "the door and S1: {going:?} {coming:?}"
    );
}

#[test]
fn a_miss_is_never_a_trap_the_strips_are_on_the_floor_and_each_is_quickly_left() {
    let room = piece(ROOM);
    // The strips lie on the floor between stones that are at most 96 px high, so a player
    // thrown out of a strip is back on a safe spot (the jump is 163 px high)...
    for h in &room.hazards {
        assert_eq!(h.rect.1 + h.rect.3, room.floor_y);
    }
    assert!(STONES
        .iter()
        .all(|s| room.floor_y - s.1 <= 0.8 * reach().jump_height));
    // ...and from the middle of the widest strip the nearest safe edge is half its width
    // away: walked in under a second, the immunity after a hit (docs/hazards.md).
    let widest = PATCHES.iter().map(|p| p.1).fold(0.0, f32::max);
    let walk_secs = (widest / 2.0) / hollow_steps::player::PlayerConfig::default().move_speed;
    assert!(walk_secs < 1.0, "{walk_secs} s");
}

#[test]
fn the_vault_overhead_is_clear_of_every_jump_of_the_run() {
    let room = piece(ROOM);
    let ceiling = room
        .terrain
        .iter()
        .filter(|t| t.1 == 0.0)
        .map(|t| t.3)
        .fold(0.0, f32::max);
    for (from, script) in [
        (arrival(&room, DOOR), to_the_key(GO)),
        (slot_arrival(), to_the_door(BACK)),
    ] {
        let top = replay(&room, from, &script)
            .samples
            .iter()
            .map(|s| s.position.y - BODY.y / 2.0)
            .fold(f32::MAX, f32::min);
        assert!(
            top >= ceiling + 32.0,
            "the body rises to {top}, the vault hangs to {ceiling}"
        );
    }
}

#[test]
fn the_shards_lie_on_the_stones_and_the_run_takes_them_all() {
    let room = piece(ROOM);
    assert_eq!(room.items.len(), 3);
    let from = arrival(&room, DOOR);
    assert_eq!(coins_taken(&room, from, &to_the_key(GO)), vec![true; 3]);
    // The way back takes them too, so the trip out is not bare.
    assert_eq!(
        coins_taken(&room, slot_arrival(), &to_the_door(BACK)),
        vec![true; 3]
    );
    // None lies on the start floor: the direct walk has no trail to follow.
    assert!(room.items.iter().all(|i| i.position.0 > PATCHES[0].0));
}
