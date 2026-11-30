//! Path scripts for Low Roof (`assets/rooms/room_114.ron`), the calm room of the corridor pieces:
//! a snug room under two roofs with a skylight between them, a low altar under the light, and a
//! trail of Amber Shards that climbs to it from both ports. There is nothing here that hurts, so
//! the proofs are that every way through is easy, the altar is the one thing to hop and the trail
//! can be picked up on the way.
use std::path::Path;

use hollow_steps::editor::RoomLayout;
use hollow_steps::editor_files::read_document;
use hollow_steps::game::VIEW_WIDTH;
use hollow_steps::item::{ITEM_SIZE, PICKUP_REACH};
use hollow_steps::piece::PieceRole;
use hollow_steps::room::RoomEdge;
use macroquad::math::Vec2;

use crate::pieces_corridors::{arrival, piece, reach};
use crate::support::path::*;

const ROOM: u32 = 114;
const BODY: Vec2 = Vec2::new(32.0, 48.0);
/// The altar's box: `x`, top, width, height.
const ALTAR: (f32, f32, f32, f32) = (256.0, 400.0, 128.0, 32.0);

/// Walk to the altar, hop onto it, take its coin, walk off and on to the other port.
fn from_the_left(lead: usize) -> PathScript {
    PathScript::new([
        run_right(lead),
        jump(10),
        run_right(60),
        wait(150),
        run_right(300),
    ])
}

fn from_the_right(lead: usize) -> PathScript {
    PathScript::new([
        run_left(lead),
        jump(10),
        run_left(60),
        wait(150),
        run_left(300),
    ])
}

/// How many of the room's coins the replay's grounded player is within pickup reach of, by the
/// shipped rule (`item::within_reach`): a grounded body within `PICKUP_REACH` of the item's box.
fn coins_taken(room: &RoomLayout, from: Arrival, script: &PathScript) -> Vec<bool> {
    let played = replay(room, from, script);
    room.items
        .iter()
        .map(|item| {
            let at = Vec2::new(item.position.0, item.position.1);
            played.samples.iter().any(|s| {
                let gap = ((at - s.position).abs() - (ITEM_SIZE + BODY) / 2.0).max(Vec2::ZERO);
                s.grounded && gap.length_squared() <= PICKUP_REACH * PICKUP_REACH
            })
        })
        .collect()
}

#[test]
fn it_is_a_middle_piece_of_weight_two_with_two_ports_and_no_slot() {
    let room = piece(ROOM);
    let mark = room.piece.expect("room_114 is a piece");
    assert_eq!(mark.role, PieceRole::Middle);
    assert_eq!(mark.weight, 2);
    assert!(room.slots.is_empty());
    let edges: Vec<RoomEdge> = room.exits.iter().map(|exit| exit.edge).collect();
    assert_eq!(edges, [RoomEdge::Left, RoomEdge::Right]);
    assert!(room
        .exits
        .iter()
        .all(|e| e.locked_by.is_none() && e.door.is_none()));
}

#[test]
fn nothing_in_it_hurts() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("assets")
        .join("rooms")
        .join(format!("room_{ROOM}.ron"));
    let document = read_document(&path).expect("the room file");
    assert!(document.enemies.is_empty(), "no enemy");
    let room = piece(ROOM);
    assert!(room.hazards.is_empty(), "no hazard");
    // The floor has no pit: the room's floor runs from wall to wall.
    assert!(room.terrain.iter().all(|t| t.1 + t.3 <= room.floor_y));
}

#[test]
fn it_is_about_two_thirds_of_a_view_wide_and_snug() {
    let room = piece(ROOM);
    let width = room.bounds.2;
    assert!(
        (0.6 * VIEW_WIDTH..=0.7 * VIEW_WIDTH).contains(&width),
        "{width} px against a view of {VIEW_WIDTH}"
    );
    // Under a roof there is room to jump a little (112 px against a 48 px body) but not to leap.
    let roofs: Vec<_> = room
        .terrain
        .iter()
        .filter(|t| t.1 == room.bounds.1)
        .collect();
    assert_eq!(roofs.len(), 2);
    for roof in roofs {
        let clear = room.floor_y - (roof.1 + roof.3);
        assert!(
            (96.0..=128.0).contains(&clear),
            "{clear} px clear under a roof"
        );
    }
}

#[test]
fn the_altar_is_the_one_landmark_and_stands_under_the_skylight() {
    let room = piece(ROOM);
    let on_floor: Vec<_> = room
        .terrain
        .iter()
        .filter(|t| t.1 + t.3 == room.floor_y)
        .collect();
    assert_eq!(on_floor.len(), 1, "one thing stands on the floor");
    assert_eq!(
        (on_floor[0].0, on_floor[0].1, on_floor[0].2, on_floor[0].3),
        ALTAR
    );
    // The skylight is the gap between the roofs and the altar is centered under it.
    let (west, east) = (&room.terrain[0], &room.terrain[1]);
    let light = (west.0 + west.2, east.0);
    assert_eq!(light, (240.0, 400.0));
    assert_eq!(ALTAR.0 + ALTAR.2 / 2.0, (light.0 + light.1) / 2.0);
    // Not a flat floor: it is one 32 px step, 20% of the jump height, no more.
    assert!(ALTAR.3 <= 0.8 * reach().jump_height);
}

#[test]
fn the_coins_form_a_trail_that_climbs_to_the_altar_from_both_ports() {
    let room = piece(ROOM);
    assert_eq!(room.items.len(), 9);
    let mut coins: Vec<(f32, f32)> = room.items.iter().map(|i| i.position).collect();
    coins.sort_by(|a, b| a.0.total_cmp(&b.0));
    let top = coins.iter().map(|c| c.1).fold(f32::MAX, f32::min);
    let peak = coins.iter().position(|c| c.1 == top).unwrap();
    // The highest coin hangs over the middle of the altar: the one place the trail points to.
    assert_eq!(peak, 4);
    assert!((ALTAR.0..=ALTAR.0 + ALTAR.2).contains(&coins[peak].0));
    // From each end the trail never goes down on the way to it.
    assert!(coins[..=peak].windows(2).all(|w| w[1].1 <= w[0].1));
    assert!(coins[peak..].windows(2).all(|w| w[1].1 >= w[0].1));
    // And it is level: the same number of coins either side, the same steps.
    for k in 1..=peak {
        let (before, after) = (coins[peak - k], coins[peak + k]);
        assert_eq!(before.1, after.1, "coin {k} either side of the peak");
        assert_eq!(coins[peak].0 - before.0, after.0 - coins[peak].0);
    }
}

#[test]
fn a_straight_walk_stops_at_the_altar_and_a_hop_clears_it() {
    let room = piece(ROOM);
    let straight = PathScript::new([run_right(500)]);
    assert_blocked(&room, arrival(&room, 0), &straight, Target::Exit(1));
    let straight = PathScript::new([run_left(500)]);
    assert_blocked(&room, arrival(&room, 1), &straight, Target::Exit(0));
}

#[test]
fn from_the_left_port_a_hop_onto_the_altar_leads_to_the_right_port() {
    let room = piece(ROOM);
    assert_reaches(
        &room,
        arrival(&room, 0),
        &from_the_left(120),
        Target::Exit(1),
    );
}

#[test]
fn from_the_right_port_a_hop_onto_the_altar_leads_to_the_left_port() {
    let room = piece(ROOM);
    assert_reaches(
        &room,
        arrival(&room, 1),
        &from_the_right(120),
        Target::Exit(0),
    );
}

#[test]
fn from_the_spawn_the_same_hop_leads_on_to_the_right_port() {
    let room = piece(ROOM);
    let lead = 120 - crate::pieces_corridors::ticks(room.spawn.0 - 50.0);
    assert_reaches(&room, Arrival::Spawn, &from_the_left(lead), Target::Exit(1));
}

#[test]
fn the_hop_can_be_taken_anywhere_in_the_last_82_px_before_the_altar() {
    let room = piece(ROOM);
    for lead in 59..=140 {
        let script = from_the_left(lead);
        assert!(
            check_reaches(&room, arrival(&room, 0), &script, Target::Exit(1)).is_ok(),
            "left, a take-off after {lead} ticks of walking"
        );
        let script = from_the_right(lead);
        assert!(
            check_reaches(&room, arrival(&room, 1), &script, Target::Exit(0)).is_ok(),
            "right, a take-off after {lead} ticks of walking"
        );
    }
}

#[test]
fn the_player_stands_on_the_altar_in_the_light_before_walking_on() {
    let room = piece(ROOM);
    let stop = PathScript::new([run_right(120), jump(10), run_right(60), wait(150)]);
    let (x, top) = (ALTAR.0, ALTAR.1);
    assert_reaches(
        &room,
        arrival(&room, 0),
        &stop,
        crate::pieces_corridors::stand(x + 8.0, top - 34.0, ALTAR.2 - 16.0, 22.0),
    );
    let stop = PathScript::new([run_left(120), jump(10), run_left(60), wait(150)]);
    assert_reaches(
        &room,
        arrival(&room, 1),
        &stop,
        crate::pieces_corridors::stand(x + 8.0, top - 34.0, ALTAR.2 - 16.0, 22.0),
    );
}

#[test]
fn the_way_through_picks_up_every_coin_of_the_trail() {
    let room = piece(ROOM);
    let left = coins_taken(&room, arrival(&room, 0), &from_the_left(120));
    let right = coins_taken(&room, arrival(&room, 1), &from_the_right(120));
    assert_eq!(left, vec![true; 9], "from the left port");
    assert_eq!(right, vec![true; 9], "from the right port");
    // The peak coin only comes with the hop: walking along the foot of the altar misses it.
    let room_coin = room
        .items
        .iter()
        .position(|i| i.position.1 < 350.0)
        .unwrap();
    let blocked = coins_taken(&room, arrival(&room, 0), &PathScript::new([run_right(500)]));
    assert!(!blocked[room_coin]);
}
