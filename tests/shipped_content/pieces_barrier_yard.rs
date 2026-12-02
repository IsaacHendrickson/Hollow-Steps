//! Path scripts for Barrier Yard (`assets/rooms/room_120.ron`): a yard split by a barrier column
//! that stands from ceiling to floor with one switch set into it. Each port has a shelf that
//! leads to the column's face, and the nail reaches the switch through the column from either
//! shelf. The replay plays a barrier as solid and does not play strikes, so the proofs are three:
//! the path to each shelf, the real swing's hitbox on the real switch from where the path ends,
//! and, with the barrier taken out of a copy of the layout (what the switch does), the way
//! through. The barrier closed is proved blocked holding both abilities.
use hollow_steps::ability::Ability;
use hollow_steps::combat::Attack;
use hollow_steps::editor::RoomLayout;
use hollow_steps::game::{VIEW_HEIGHT, VIEW_WIDTH};
use hollow_steps::item::{ITEM_SIZE, PICKUP_REACH};
use hollow_steps::piece::PieceRole;
use hollow_steps::puzzle::RoomPuzzles;
use hollow_steps::room::RoomEdge;
use hollow_steps::timestep::FIXED_STEP_SECONDS;
use macroquad::math::{Rect, Vec2};

use crate::pieces_corridors::{arrival, piece, reach, ticks};
use crate::pieces_gates::coins_taken;
use crate::support::path::*;

const ROOM: u32 = 120;
const BODY: Vec2 = Vec2::new(32.0, 48.0);
/// The shelves: `(x, top, width)`; each ends at the column's face.
const LEFT_SHELF: (f32, f32, f32) = (556.0, 444.0, 128.0);
const RIGHT_SHELF: (f32, f32, f32) = (756.0, 444.0, 128.0);
/// The column: its `x` and width.
const COLUMN: (f32, f32) = (684.0, 72.0);

fn start(room: &RoomLayout, index: usize) -> f32 {
    match arrival(room, index) {
        Arrival::At(point) => point.x,
        Arrival::Spawn => room.spawn.0,
    }
}

/// From the Left port: run, jump up beside the shelf (`back` px short of it), land on it and walk
/// to the column's face.
fn left_shelf(room: &RoomLayout, back: f32, hold: usize) -> PathScript {
    PathScript::new([
        run_right(ticks(LEFT_SHELF.0 - 16.0 - back - start(room, 0))),
        jump(hold),
        run_right(60),
        run_right(120),
        wait(30),
    ])
}

/// From the Right port, the mirror image.
fn right_shelf(room: &RoomLayout, back: f32, hold: usize) -> PathScript {
    PathScript::new([
        run_left(ticks(
            start(room, 1) - (RIGHT_SHELF.0 + RIGHT_SHELF.2 + 16.0 + back),
        )),
        jump(hold),
        run_left(60),
        run_left(120),
        wait(30),
    ])
}

fn on_shelf(shelf: (f32, f32, f32)) -> Target {
    Target::area(shelf.0 + 8.0, shelf.1 - 34.0, shelf.2 - 16.0, 22.0)
}

/// The room with its barriers gone: what the layout is once the switch has been struck.
fn switched_on(room: &RoomLayout) -> RoomLayout {
    let mut open = room.clone();
    open.barriers.clear();
    open
}

/// Where the replay ends, and whether the real swing there (a forward strike facing `facing`)
/// turns the room's switch on.
fn strikes_switch(room: &RoomLayout, from: Arrival, script: &PathScript, facing: f32) -> bool {
    let played = replay(room, from, script);
    let end = played.last();
    assert!(end.grounded, "the swing is struck from the shelf");
    let mut attack = Attack::default();
    attack.update(true, facing, FIXED_STEP_SECONDS);
    let hitbox = attack
        .hitbox(end.position, BODY)
        .expect("the swing is active");
    let mut puzzles = RoomPuzzles::from_layout(room);
    !puzzles.strike(hitbox, attack.id()).switched_on.is_empty()
}

/// How far the swing's box overlaps the switch, along each axis, in px.
fn overlap(room: &RoomLayout, from: Arrival, script: &PathScript, facing: f32) -> Vec2 {
    let end = replay(room, from, script).last().position;
    let mut attack = Attack::default();
    attack.update(true, facing, FIXED_STEP_SECONDS);
    let hit: Rect = attack.hitbox(end, BODY).expect("the swing is active");
    let switch = room.switches[0].rect();
    Vec2::new(
        hit.right().min(switch.right()) - hit.x.max(switch.x),
        hit.bottom().min(switch.bottom()) - hit.y.max(switch.y),
    )
}

#[test]
fn it_is_a_middle_piece_of_weight_two_with_two_ports_and_no_slot() {
    let room = piece(ROOM);
    let mark = room.piece.expect("room_120 is a piece");
    assert_eq!(mark.role, PieceRole::Middle);
    assert_eq!(mark.weight, 2);
    assert!(room.slots.is_empty());
    let edges: Vec<RoomEdge> = room.exits.iter().map(|exit| exit.edge).collect();
    assert_eq!(edges, [RoomEdge::Left, RoomEdge::Right]);
    assert!(room
        .exits
        .iter()
        .all(|e| e.locked_by.is_none() && e.door.is_none()));
    assert_ne!(room.exits[0].target_room, room.exits[1].target_room);
    assert!(room.gates.is_empty(), "the switch is the room's one ask");
}

#[test]
fn it_is_one_and_a_half_views_wide_one_view_tall_and_nothing_in_it_hurts() {
    let room = piece(ROOM);
    assert!(
        (1.4 * VIEW_WIDTH..=1.6 * VIEW_WIDTH).contains(&room.bounds.2),
        "{} px wide against a view of {VIEW_WIDTH}",
        room.bounds.2
    );
    assert!((0.9 * VIEW_HEIGHT..=1.1 * VIEW_HEIGHT).contains(&room.bounds.3));
    assert!(room.hazards.is_empty());
    assert!(room.breakables.is_empty());
}

#[test]
fn one_switch_is_set_into_a_barrier_column_that_fills_the_room_from_ceiling_to_floor() {
    let room = piece(ROOM);
    assert_eq!(room.switches.len(), 1);
    assert_eq!(room.barriers.len(), 2, "an upper and a lower segment");
    let switch = room.switches[0].rect();
    assert!(room
        .barriers
        .iter()
        .all(|b| b.switch == room.switches[0].id));
    let mut segments: Vec<Rect> = room.barriers.iter().map(|b| b.rect()).collect();
    segments.sort_by(|a, b| a.y.total_cmp(&b.y));
    let (upper, lower) = (segments[0], segments[1]);
    // Ceiling to floor, one column.
    assert_eq!(upper.y, room.bounds.1);
    assert_eq!(lower.bottom(), room.floor_y);
    assert_eq!((upper.x, upper.w), COLUMN);
    assert_eq!((lower.x, lower.w), COLUMN);
    // The switch fills the slot between them, inside the column, so it is seen from the face.
    assert_eq!((upper.bottom(), lower.y), (switch.y, switch.bottom()));
    assert!(switch.x >= upper.x && switch.right() <= upper.right());
    // The slot is too low for a body to squeeze through, with room to spare.
    assert!(
        switch.h <= BODY.y / 2.0,
        "a {} px slot against a {} px body",
        switch.h,
        BODY.y
    );
}

#[test]
fn each_shelf_is_a_hop_from_the_floor_and_leaves_room_to_walk_under_it() {
    let room = piece(ROOM);
    for shelf in [LEFT_SHELF, RIGHT_SHELF] {
        let rise = room.floor_y - shelf.1;
        // An ordinary hop: at most 80% of the no-ability jump height.
        assert!(
            rise <= 0.8 * reach().jump_height,
            "{rise} px of {}",
            reach().jump_height
        );
        // The shelf is a slab; the clearance under it is the way through with the barrier open.
        let slab = room
            .terrain
            .iter()
            .find(|t| t.0 == shelf.0)
            .expect("the shelf");
        assert_eq!((slab.1, slab.2), (shelf.1, shelf.2));
        assert!(room.floor_y - (slab.1 + slab.3) >= BODY.y + 16.0);
    }
    assert_eq!(LEFT_SHELF.0 + LEFT_SHELF.2, COLUMN.0, "ends at the face");
    assert_eq!(RIGHT_SHELF.0, COLUMN.0 + COLUMN.1);
}

#[test]
fn from_the_left_port_a_hop_leads_onto_the_left_shelf_at_the_barrier() {
    let room = piece(ROOM);
    for back in [24.0, 40.0, 56.0, 80.0] {
        for hold in [30, 60, 100] {
            assert_reaches(
                &room,
                arrival(&room, 0),
                &left_shelf(&room, back, hold),
                on_shelf(LEFT_SHELF),
            );
        }
    }
}

#[test]
fn from_the_right_port_a_hop_leads_onto_the_right_shelf_at_the_barrier() {
    let room = piece(ROOM);
    for back in [24.0, 40.0, 56.0, 80.0] {
        for hold in [30, 60, 100] {
            assert_reaches(
                &room,
                arrival(&room, 1),
                &right_shelf(&room, back, hold),
                on_shelf(RIGHT_SHELF),
            );
        }
    }
}

#[test]
fn the_nail_strikes_the_switch_through_the_barrier_from_both_shelves() {
    let room = piece(ROOM);
    let from_left = left_shelf(&room, 40.0, 60);
    assert!(strikes_switch(&room, arrival(&room, 0), &from_left, 1.0));
    let from_right = right_shelf(&room, 40.0, 60);
    assert!(strikes_switch(&room, arrival(&room, 1), &from_right, -1.0));
    // With more than an edge to spare (the overlap is more than a few px wide and tall).
    let w = overlap(&room, arrival(&room, 0), &from_left, 1.0);
    assert!(w.x >= 8.0 && w.y >= 16.0, "{w:?}");
    let w = overlap(&room, arrival(&room, 1), &from_right, -1.0);
    assert!(w.x >= 8.0 && w.y >= 16.0, "{w:?}");
}

#[test]
fn a_swing_facing_away_or_from_the_floor_does_not_turn_it_on() {
    let room = piece(ROOM);
    let from_left = left_shelf(&room, 40.0, 60);
    assert!(!strikes_switch(&room, arrival(&room, 0), &from_left, -1.0));
    // On the floor at the face: the switch is 80 px above the swing.
    let walk = PathScript::new([run_right(400), wait(10)]);
    assert!(!strikes_switch(&room, arrival(&room, 0), &walk, 1.0));
}

#[test]
fn closed_there_is_no_way_past_the_barrier_even_holding_both_abilities() {
    let room = piece(ROOM);
    let abilities = |script: PathScript| {
        script
            .with_ability(Ability::Dash)
            .with_ability(Ability::DoubleJump)
    };
    // Along the floor, along the shelf and over its end, with a dash, with two jumps.
    let floor_right = abilities(PathScript::new([run_right(900), wait(10)]));
    let floor_left = abilities(PathScript::new([run_left(900), wait(10)]));
    assert_blocked(&room, arrival(&room, 0), &floor_right, Target::Exit(1));
    assert_blocked(&room, arrival(&room, 1), &floor_left, Target::Exit(0));
    for hold in [60, 120, 200] {
        let from_left = abilities(PathScript::new([
            run_right(ticks(LEFT_SHELF.0 - 16.0 - 40.0 - start(&room, 0))),
            jump(hold),
            run_right(60),
            run_right(60),
            jump(hold),
            run_right(40),
            dash(),
            run_right(300),
            wait(10),
        ]));
        assert_blocked(&room, arrival(&room, 0), &from_left, Target::Exit(1));
        let from_right = abilities(PathScript::new([
            run_left(ticks(
                start(&room, 1) - (RIGHT_SHELF.0 + RIGHT_SHELF.2 + 16.0 + 40.0),
            )),
            jump(hold),
            run_left(60),
            run_left(60),
            jump(hold),
            run_left(40),
            dash(),
            run_left(300),
            wait(10),
        ]));
        assert_blocked(&room, arrival(&room, 1), &from_right, Target::Exit(0));
    }
}

#[test]
fn open_the_floor_runs_through_from_either_port_to_the_other() {
    let room = piece(ROOM);
    let open = switched_on(&room);
    let right = PathScript::new([run_right(ticks(room.bounds.2 - 50.0)), wait(10)]);
    assert_reaches(&open, arrival(&open, 0), &right, Target::Exit(1));
    let left = PathScript::new([run_left(ticks(room.bounds.2 - 50.0)), wait(10)]);
    assert_reaches(&open, arrival(&open, 1), &left, Target::Exit(0));
    // And the same walk with the barrier standing goes nowhere (the same two scripts, closed).
    assert_blocked(&room, arrival(&room, 0), &right, Target::Exit(1));
    assert_blocked(&room, arrival(&room, 1), &left, Target::Exit(0));
}

#[test]
fn the_three_coins_in_the_column_are_out_of_reach_until_it_opens_and_taken_on_the_way_through() {
    let room = piece(ROOM);
    let column: Vec<usize> = (0..room.items.len())
        .filter(|&i| (COLUMN.0..COLUMN.0 + COLUMN.1).contains(&room.items[i].position.0))
        .collect();
    assert_eq!(column.len(), 3);
    // Clearance: a body at the face is more than the pickup reach from a coin in the column.
    let coin = Vec2::new(
        room.items[column[0]].position.0,
        room.items[column[0]].position.1,
    );
    let dx = (coin.x - (COLUMN.0 - BODY.x / 2.0)).abs() - (ITEM_SIZE.x + BODY.x) / 2.0;
    assert!(
        dx > PICKUP_REACH,
        "{dx} px against a reach of {PICKUP_REACH}"
    );
    // Closed: neither shelf walk takes one of them.
    for (script, from) in [
        (left_shelf(&room, 40.0, 60), arrival(&room, 0)),
        (right_shelf(&room, 40.0, 60), arrival(&room, 1)),
    ] {
        let taken = coins_taken(&room, from, &script);
        assert!(column.iter().all(|&i| !taken[i]), "{taken:?}");
    }
    // Open: the walk along the floor takes all three, from either port.
    let open = switched_on(&room);
    let right = PathScript::new([run_right(ticks(room.bounds.2 - 50.0)), wait(10)]);
    let left = PathScript::new([run_left(ticks(room.bounds.2 - 50.0)), wait(10)]);
    for (script, from) in [(right, arrival(&open, 0)), (left, arrival(&open, 1))] {
        let taken = coins_taken(&open, from, &script);
        assert!(column.iter().all(|&i| taken[i]), "{taken:?}");
    }
}

#[test]
fn the_four_shelf_coins_are_on_the_shelves_and_taken_by_walking_each_to_the_face() {
    let room = piece(ROOM);
    let shelf_coins: Vec<usize> = (0..room.items.len())
        .filter(|&i| room.items[i].position.1 < LEFT_SHELF.1)
        .collect();
    assert_eq!(shelf_coins.len(), 4);
    let left = coins_taken(&room, arrival(&room, 0), &left_shelf(&room, 40.0, 60));
    let right = coins_taken(&room, arrival(&room, 1), &right_shelf(&room, 40.0, 60));
    for &i in &shelf_coins {
        let x = room.items[i].position.0;
        let taken = if x < COLUMN.0 { &left } else { &right };
        assert!(taken[i], "the coin at {x} on its own shelf");
        let other = if x < COLUMN.0 { &right } else { &left };
        assert!(
            !other[i],
            "the coin at {x} is behind the barrier from the other port"
        );
    }
}
