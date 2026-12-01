//! Path scripts for Quiet Alcove (`assets/rooms/room_117.ron`), the reward piece of the side
//! rooms: a door, a two-tier altar under an open shaft of light, an Ability slot on the top tier
//! and a trail of Amber Shards up one side and down the other. Nothing here hurts, so the proofs
//! are that the slot can be seen from the door, that the way to it and back is easy, and that
//! looking around is paid: the far side of the altar holds shards the straight walk leaves.
//! Like the other pieces' scripts these name coordinates: a path needs them, and they are the
//! room's own numbers read back from its file.
use hollow_steps::game::{VIEW_HEIGHT, VIEW_WIDTH};
use hollow_steps::item::Item;
use hollow_steps::piece::{PieceRole, SlotKind};
use macroquad::math::Vec2;

use crate::pieces_corridors::{arrival, piece, reach, stand};
use crate::pieces_side_rooms::{coins_taken, doors, takes, BODY};
use crate::support::path::*;

const ROOM: u32 = 117;
const DOOR: usize = 0;
/// The altar's two tiers, `(x, top, width, height)`: each 32 px higher than the one below.
const LOWER: (f32, f32, f32, f32) = (176.0, 400.0, 240.0, 32.0);
const UPPER: (f32, f32, f32, f32) = (248.0, 368.0, 96.0, 64.0);
/// The two halves of the roof, with the shaft of light between them over the lower tier.
const ROOFS: [(f32, f32, f32, f32); 2] = [(0.0, 0.0, 176.0, 208.0), (416.0, 0.0, 64.0, 208.0)];
/// The Ability slot's center, on the top tier.
const SLOT: Vec2 = Vec2::new(296.0, 348.0);
/// Where the body's center stands on the top tier, and in the room's door.
const ON_TOP: f32 = 344.0;

/// Walk right `lead` ticks, hop with a short hold, and run on: the one jump of the intended path
/// (the smallest jump rises 82 px, the altar is 64 px high), then a rest to settle.
fn to_the_altar(lead: usize, run: usize) -> PathScript {
    PathScript::new([run_right(lead), jump(10), run_right(run), wait(150)])
}

/// The same climb in two small hops, one per tier, each followed by a rest.
fn tier_by_tier() -> PathScript {
    PathScript::new([
        run_right(40),
        jump(1),
        run_right(30),
        wait(60),
        run_right(40),
        jump(1),
        run_right(30),
        wait(150),
    ])
}

/// The standing place by the slot: the body's center on the top tier, within a step of the slot.
fn at_the_slot() -> Target {
    stand(SLOT.x - 24.0, ON_TOP - 24.0, 48.0, 48.0)
}

/// Where a player stands on the top tier to begin the way back.
fn slot_arrival() -> Arrival {
    Arrival::At(Vec2::new(SLOT.x, ON_TOP))
}

/// How many values of `range` give a script that reaches `target`.
fn window(
    room: &hollow_steps::editor::RoomLayout,
    from: Arrival,
    target: Target,
    range: std::ops::Range<usize>,
    make: impl Fn(usize) -> PathScript,
) -> usize {
    range
        .filter(|n| check_reaches(room, from, &make(*n), target).is_ok())
        .count()
}

#[test]
fn it_is_a_middle_piece_of_weight_two_with_one_door_port_and_one_ability_slot() {
    let room = piece(ROOM);
    let mark = room.piece.expect("room_117 is a piece");
    assert_eq!(mark.role, PieceRole::Middle);
    assert_eq!(mark.weight, 2);
    assert_eq!(room.exits.len(), 1);
    assert_eq!(doors(&room), [DOOR]);
    assert!(room.exits[DOOR].locked_by.is_none());
    assert_eq!(room.slots.len(), 1);
    assert_eq!(room.slots[0].kind, SlotKind::Ability);
    assert_eq!(
        Vec2::new(room.slots[0].position.0, room.slots[0].position.1),
        SLOT
    );
    // A piece holds no Key item and needs no ability: the slot is a reward, not a toll.
    assert!(room.items.iter().all(|i| i.item == Item::AmberShard));
    assert!(room.gates.is_empty());
}

#[test]
fn nothing_in_it_hurts() {
    let room = piece(ROOM);
    assert!(room.hazards.is_empty());
    assert!(room.breakables.is_empty() && room.switches.is_empty() && room.barriers.is_empty());
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("assets")
        .join("rooms")
        .join(format!("room_{ROOM}.ron"));
    let document = hollow_steps::editor_files::read_document(&path).expect("the room file");
    assert!(document.enemies.is_empty() && document.boss.is_none());
}

#[test]
fn it_is_half_a_view_wide_and_low_enough_to_be_seen_whole() {
    let room = piece(ROOM);
    assert_eq!(room.bounds.2, 0.5 * VIEW_WIDTH);
    assert!(room.bounds.3 < VIEW_HEIGHT);
    assert_eq!(room.floor_y, room.bounds.3);
}

#[test]
fn it_is_not_a_flat_box_the_altar_is_the_one_landmark_under_an_open_shaft() {
    let room = piece(ROOM);
    for solid in [LOWER, UPPER, ROOFS[0], ROOFS[1]] {
        assert!(room.terrain.contains(&solid), "{solid:?}");
    }
    assert_eq!(
        room.terrain.len(),
        4,
        "the altar and the roof, nothing else"
    );
    // Three heights to stand at: the floor and the two tiers, each a 32 px step.
    assert_eq!(room.floor_y - LOWER.1, 32.0);
    assert_eq!(LOWER.1 - UPPER.1, 32.0);
    // The altar is the only thing that stands on the floor: it is the landmark.
    let standing: Vec<_> = room
        .terrain
        .iter()
        .filter(|t| t.1 + t.3 >= room.floor_y)
        .collect();
    assert_eq!(standing.len(), 2);
    // The shaft: nothing hangs over the lower tier, and it is exactly as wide as the tier.
    let (shaft_left, shaft_right) = (ROOFS[0].0 + ROOFS[0].2, ROOFS[1].0);
    assert_eq!((shaft_left, shaft_right), (LOWER.0, LOWER.0 + LOWER.2));
    // The top tier is centered in the shaft and the slot is centered on the top tier.
    assert_eq!(UPPER.0 + UPPER.2 / 2.0, (shaft_left + shaft_right) / 2.0);
    assert_eq!(SLOT.x, UPPER.0 + UPPER.2 / 2.0);
}

#[test]
fn the_slot_lies_on_the_top_tier_and_is_seen_from_the_door_before_a_step_is_taken() {
    let room = piece(ROOM);
    // On the top tier, a little above its surface, outside every solid.
    assert!((UPPER.0..=UPPER.0 + UPPER.2).contains(&SLOT.x));
    assert!((0.0..=24.0).contains(&(UPPER.1 - SLOT.y)));
    // The whole room is inside one camera view, and the straight line from the player's eyes
    // at the door to the slot crosses no solid.
    assert!(room.bounds.2 <= VIEW_WIDTH && room.bounds.3 <= VIEW_HEIGHT);
    let Arrival::At(eyes) = arrival(&room, DOOR) else {
        unreachable!()
    };
    let eyes = eyes - Vec2::new(0.0, BODY.y / 4.0);
    for step in 0..=256 {
        let at = eyes + (SLOT - eyes) * (step as f32 / 256.0);
        assert!(
            room.terrain
                .iter()
                .all(|t| !(t.0..=t.0 + t.2).contains(&at.x) || !(t.1..=t.1 + t.3).contains(&at.y)),
            "the line of sight is blocked at {at:?}"
        );
    }
}

#[test]
fn the_door_arrival_is_the_spawn_on_the_floor_and_clear_of_every_solid() {
    let room = piece(ROOM);
    let Arrival::At(point) = arrival(&room, DOOR) else {
        unreachable!()
    };
    assert_eq!(point, Vec2::new(80.0, room.floor_y - BODY.y / 2.0));
    assert_eq!(room.spawn, (point.x, point.y));
    assert!(
        replay(&room, arrival(&room, DOOR), &PathScript::new([wait(30)]))
            .last()
            .grounded
    );
    // The nearest solid is the altar, a long way off (nothing here hurts, but the arrival is
    // still a clear floor).
    assert!(LOWER.0 - (point.x + BODY.x / 2.0) >= 2.0 * BODY.x);
}

#[test]
fn every_step_is_within_80_percent_of_the_plain_jump_height() {
    let reach = reach();
    let altar = piece(ROOM).floor_y - UPPER.1;
    assert_eq!(altar, 64.0);
    assert!(altar <= 0.8 * reach.jump_height);
}

#[test]
fn a_walk_along_the_floor_without_a_jump_stops_at_the_altar() {
    let room = piece(ROOM);
    let walk = PathScript::new([run_right(300)]);
    assert_blocked(&room, arrival(&room, DOOR), &walk, at_the_slot());
    let end = replay(&room, arrival(&room, DOOR), &walk).last().position;
    assert!(
        end.x < LOWER.0,
        "it is held at the foot of the lower tier, at {end:?}"
    );
}

#[test]
fn from_the_door_one_hop_leads_to_the_slot() {
    let room = piece(ROOM);
    let from = arrival(&room, DOOR);
    let script = to_the_altar(60, 80);
    assert_reaches(&room, from, &script, at_the_slot());
    assert_reaches(&room, Arrival::Spawn, &script, at_the_slot());
    assert!(
        takes(&room, from, &script, SLOT),
        "the player stands within pickup reach of it"
    );
}

#[test]
fn from_the_door_the_altar_can_be_climbed_tier_by_tier_too() {
    let room = piece(ROOM);
    let from = arrival(&room, DOOR);
    assert_reaches(&room, from, &tier_by_tier(), at_the_slot());
    assert!(takes(&room, from, &tier_by_tier(), SLOT));
}

#[test]
fn the_hop_has_a_roomy_window_in_both_the_take_off_and_the_landing() {
    let room = piece(ROOM);
    let from = arrival(&room, DOOR);
    // The walk before the jump can be any length from the first steps to a long push against
    // the altar's foot (the wall holds the player there) ...
    let leads = window(&room, from, at_the_slot(), 0..200, |lead| {
        to_the_altar(lead, 80)
    });
    assert!(leads >= 100, "{leads} ticks");
    // ... and the run after it can be 20 ticks (37 px) long or more in its error.
    let runs = window(&room, from, at_the_slot(), 0..200, |run| {
        to_the_altar(60, run)
    });
    assert!(runs >= 20, "{runs} ticks");
}

#[test]
fn from_the_slot_the_way_back_leads_through_the_door() {
    let room = piece(ROOM);
    let script = PathScript::new([run_left(130), wait(30)]);
    assert_reaches(&room, slot_arrival(), &script, Target::Exit(DOOR));
    // The player is on the ground in the door, having stepped down both tiers without a jump.
    let end = replay(&room, slot_arrival(), &script).last().clone();
    assert!(
        end.grounded && (56.0..=104.0).contains(&end.position.x),
        "{end:?}"
    );
    let window = window(&room, slot_arrival(), Target::Exit(DOOR), 0..300, |run| {
        PathScript::new([run_left(run), wait(30)])
    });
    assert!(window >= 100, "{window} ticks");
}

#[test]
fn the_vault_overhead_is_clear_of_every_jump_of_the_visit() {
    let room = piece(ROOM);
    let ceiling = ROOFS[0].1 + ROOFS[0].3;
    for script in [to_the_altar(60, 80), tier_by_tier()] {
        let top = replay(&room, arrival(&room, DOOR), &script)
            .samples
            .iter()
            .map(|s| s.position.y - BODY.y / 2.0)
            .fold(f32::MAX, f32::min);
        assert!(
            top >= ceiling + 32.0,
            "the body rises to {top}, the roof hangs to {ceiling}"
        );
    }
}

#[test]
fn the_trail_climbs_the_near_side_and_the_far_side_holds_the_rest() {
    let room = piece(ROOM);
    assert_eq!(room.items.len(), 6);
    let from = arrival(&room, DOOR);
    // Up the near side tier by tier takes the first three shards...
    let near = coins_taken(&room, from, &tier_by_tier());
    assert!(near[..3].iter().all(|taken| *taken), "{near:?}");
    // ... and walking on over the altar and down the far side takes the other three. A visitor
    // who only walks to the slot and back leaves the two on the far side, one who looks around
    // does not.
    let over = PathScript::new([
        run_right(40),
        jump(1),
        run_right(30),
        wait(60),
        run_right(40),
        jump(1),
        run_right(30),
        wait(60),
        run_right(260),
        wait(30),
    ]);
    assert_eq!(coins_taken(&room, from, &over), vec![true; 6]);
    // The straight way to the slot (one hop, the floor shard and the two by the slot on the
    // way) misses the two on the far side.
    let straight = coins_taken(&room, from, &to_the_altar(60, 80));
    assert!(straight[4..].iter().all(|taken| !*taken), "{straight:?}");
    assert!(straight[2] && straight[3], "{straight:?}");
}
