//! Path scripts for The Watched Ledge (`assets/rooms/room_113.ron`). The path replay plays no
//! enemies, so each script here is also checked against the room's real enemy: it is built from
//! the shipped definition and stepped tick by tick on the room's own terrain, and its body is
//! compared with the player's body on every tick of the replay. "Never touched" below means no tick
//! where the two boxes overlap.
use std::path::Path;

use hollow_steps::editor::RoomLayout;
use hollow_steps::editor_files::read_document;
use hollow_steps::enemy::{Enemy, EnemyDefinitions};
use hollow_steps::exit_arrival::arrival_next_to;
use hollow_steps::piece::PieceRole;
use hollow_steps::room::{load_room_enemies, RoomEdge};
use hollow_steps::terrain::Terrain;
use hollow_steps::timestep::FIXED_STEP_SECONDS;
use macroquad::math::{Rect, Vec2};

use crate::pieces_corridors::{arrival, piece, reach};
use crate::support::path::*;

const ROOM: u32 = 113;
/// The player's body, from `docs/reach.md`'s ruler.
const BODY: Vec2 = Vec2::new(32.0, 48.0);

fn room_path() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("assets")
        .join("rooms")
        .join(format!("room_{ROOM}.ron"))
}

/// The enemy's box on every tick from the moment the player arrives (tick 0) for `ticks` ticks.
fn enemy_track(room: &RoomLayout, ticks: usize) -> Vec<Rect> {
    let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
    let definitions = EnemyDefinitions::load(&assets).expect("enemy definitions");
    let bounds = room.world_bounds();
    let mut enemies = load_room_enemies(&room_path(), &definitions, bounds).expect("room enemies");
    assert_eq!(enemies.len(), 1, "one enemy");
    let terrain = Terrain::from_tuples(&room.terrain);
    let enemy = &mut enemies[0];
    let rect = |e: &Enemy| {
        let (p, s) = (e.position(), e.size());
        Rect::new(p.x - s.x / 2.0, p.y - s.y / 2.0, s.x, s.y)
    };
    let mut track = vec![rect(enemy)];
    for _ in 0..ticks {
        // A patrol ignores the player: it is told a point far outside the room.
        let far = Vec2::new(-1.0e4, 0.0);
        enemy.update_with_terrain(far, BODY, FIXED_STEP_SECONDS, bounds, &terrain);
        track.push(rect(enemy));
    }
    track
}

/// The ticks at which the player's body overlaps the enemy's.
fn contacts(room: &RoomLayout, from: Arrival, script: &PathScript) -> Vec<usize> {
    let played = replay(room, from, script);
    let track = enemy_track(room, played.samples.len());
    played
        .samples
        .iter()
        .filter(|s| {
            let body = Rect::new(s.position.x - 16.0, s.position.y - 24.0, BODY.x, BODY.y);
            body.overlaps(&track[s.tick])
        })
        .map(|s| s.tick)
        .collect()
}

/// Left port to Right port through the bay. `run_at` is how long the player waits at the lane
/// mouth, `jump_at` how long in the bay before the straight jump (ticks).
fn from_the_left(run_at: usize, jump_at: usize) -> PathScript {
    PathScript::new([
        // Hop the rubble to the lane mouth.
        run_right(119),
        jump(20),
        run_right(120),
        wait(run_at),
        // Into the bay, wait for the enemy, jump straight up as it passes underneath.
        run_right(220),
        wait(jump_at),
        jump(90),
        wait(190),
        // Out of the lane, up the step and the ledge, over the low block, to the port.
        run_right(196),
        wait(30),
        run_right(85),
        jump(20),
        run_right(40),
        wait(60),
        run_right(85),
        jump(20),
        run_right(40),
        wait(60),
        run_right(94),
        jump(50),
        run_right(160),
        wait(30),
        run_right(70),
    ])
}

/// Right port to Left port through the bay, the same way round.
fn from_the_right(run_at: usize, jump_at: usize) -> PathScript {
    PathScript::new([
        // Over the low block, off the ledge, down the step to the floor beside the east pier.
        run_left(130),
        jump(20),
        run_left(160),
        wait(60),
        run_left(33),
        jump(30),
        run_left(120),
        wait(run_at),
        // Into the bay, wait for the enemy, jump straight up as it passes underneath.
        run_left(190),
        wait(jump_at),
        jump(90),
        wait(190),
        // Out of the lane, over the rubble, to the port.
        run_left(201),
        wait(30),
        run_left(85),
        jump(20),
        run_left(200),
    ])
}

/// The waits that put the jump in the middle of its window.
const RUN_AT_LEFT: usize = 200;
const JUMP_AT_LEFT: usize = 262;
const RUN_AT_RIGHT: usize = 685;
const JUMP_AT_RIGHT: usize = 196;

#[test]
fn it_is_a_middle_piece_of_weight_three_with_two_ports_and_no_slot() {
    let room = piece(ROOM);
    let mark = room.piece.expect("room_113 is a piece");
    assert_eq!(mark.role, PieceRole::Middle);
    assert_eq!(mark.weight, 3);
    assert!(room.slots.is_empty());
    let edges: Vec<RoomEdge> = room.exits.iter().map(|exit| exit.edge).collect();
    assert_eq!(edges, [RoomEdge::Left, RoomEdge::Right]);
    assert!(room
        .exits
        .iter()
        .all(|e| e.locked_by.is_none() && e.door.is_none()));
    assert!(room.hazards.is_empty());
}

#[test]
fn it_holds_one_patrol_enemy_whose_range_stays_inside_the_lane() {
    let document = read_document(&room_path()).expect("the room file");
    assert_eq!(document.enemies.len(), 1);
    let enemy = &document.enemies[0];
    assert_eq!(enemy.definition, "patrol");
    // Body centers: the box (36 wide) spans 542 to 1074, inside the piers' 480 to 1136.
    assert_eq!((enemy.patrol_left, enemy.patrol_right), (560.0, 1056.0));
}

#[test]
fn the_enemy_stays_two_player_widths_from_both_arrival_areas() {
    let room = piece(ROOM);
    let (left, right) = (560.0 - 18.0, 1056.0 + 18.0);
    let west = arrival_next_to(&room, 0).expect("an arrival").x;
    let east = arrival_next_to(&room, 1).expect("an arrival").x;
    assert!(left - (west + 16.0) >= 2.0 * BODY.x, "{west}");
    assert!(east - 16.0 - right >= 2.0 * BODY.x, "{east}");
}

#[test]
fn from_the_left_port_the_ledge_is_reached_through_the_bay_without_a_touch() {
    let room = piece(ROOM);
    let script = from_the_left(RUN_AT_LEFT, JUMP_AT_LEFT);
    assert_reaches(&room, arrival(&room, 0), &script, Target::Exit(1));
    assert_eq!(
        contacts(&room, arrival(&room, 0), &script),
        Vec::<usize>::new()
    );
}

#[test]
fn from_the_right_port_the_court_is_reached_through_the_bay_without_a_touch() {
    let room = piece(ROOM);
    let script = from_the_right(RUN_AT_RIGHT, JUMP_AT_RIGHT);
    assert_reaches(&room, arrival(&room, 1), &script, Target::Exit(0));
    assert_eq!(
        contacts(&room, arrival(&room, 1), &script),
        Vec::<usize>::new()
    );
}

#[test]
fn a_straight_run_through_the_lane_meets_the_enemy() {
    let room = piece(ROOM);
    let script = PathScript::new([run_right(119), jump(20), run_right(1200)]);
    assert!(!contacts(&room, arrival(&room, 0), &script).is_empty());
    let script = PathScript::new([run_left(130), jump(20), run_left(160), run_left(1200)]);
    assert!(!contacts(&room, arrival(&room, 1), &script).is_empty());
}

#[test]
fn standing_in_the_bay_without_jumping_is_hit() {
    let room = piece(ROOM);
    let script = from_the_left(RUN_AT_LEFT, JUMP_AT_LEFT);
    // The same walk, but the jump is left out.
    let wait_only = PathScript::new([
        run_right(119),
        jump(20),
        run_right(120),
        wait(RUN_AT_LEFT),
        run_right(220),
        wait(JUMP_AT_LEFT + 280),
    ]);
    assert!(!contacts(&room, arrival(&room, 0), &wait_only).is_empty());
    assert!(contacts(&room, arrival(&room, 0), &script).is_empty());
}

#[test]
fn the_jump_in_the_bay_has_a_window_of_about_a_third_of_a_second_from_each_side() {
    // Hard but fair: 34 ticks (0.28 s) of jump presses clear the enemy from either side.
    let room = piece(ROOM);
    for jump_at in 250..=274 {
        let script = from_the_left(RUN_AT_LEFT, jump_at);
        let hits = contacts(&room, arrival(&room, 0), &script);
        assert!(
            hits.is_empty(),
            "left, a jump {jump_at} ticks into the wait: {hits:?}"
        );
        assert!(check_reaches(&room, arrival(&room, 0), &script, Target::Exit(1)).is_ok());
    }
    for jump_at in 183..=209 {
        let script = from_the_right(RUN_AT_RIGHT, jump_at);
        let hits = contacts(&room, arrival(&room, 1), &script);
        assert!(
            hits.is_empty(),
            "right, a jump {jump_at} ticks into the wait: {hits:?}"
        );
        assert!(check_reaches(&room, arrival(&room, 1), &script, Target::Exit(0)).is_ok());
    }
    // Too early lands on the enemy, too late meets it before the jump.
    for (from, jump_at) in [(0, 235), (0, 290), (1, 165), (1, 225)] {
        let script = if from == 0 {
            from_the_left(RUN_AT_LEFT, jump_at)
        } else {
            from_the_right(RUN_AT_RIGHT, jump_at)
        };
        let hits = contacts(&room, arrival(&room, from), &script);
        assert!(
            !hits.is_empty(),
            "port {from}, a jump {jump_at} ticks in is not hit"
        );
    }
}

#[test]
fn the_player_may_wait_at_the_mouth_for_a_long_time_before_running() {
    // The run to the bay only has to start once the enemy has passed it and finish before it
    // comes back: a window of several seconds.
    let room = piece(ROOM);
    for run_at in (100..=440).step_by(20) {
        let script = from_the_left(run_at, JUMP_AT_LEFT + RUN_AT_LEFT - run_at);
        let hits = contacts(&room, arrival(&room, 0), &script);
        assert!(hits.is_empty(), "left, waiting {run_at} ticks: {hits:?}");
    }
    for run_at in (440..=700).step_by(20) {
        let script = from_the_right(run_at, JUMP_AT_RIGHT + RUN_AT_RIGHT - run_at);
        let hits = contacts(&room, arrival(&room, 1), &script);
        assert!(hits.is_empty(), "right, waiting {run_at} ticks: {hits:?}");
    }
}

#[test]
fn no_hop_under_a_pier_clears_the_enemy() {
    // Under a pier the roof lets the body rise 48 px and the enemy is 36 px high: whatever tick
    // the jump is pressed at, the enemy's pass over the player's spot touches the player.
    let room = piece(ROOM);
    for press in 1100..=1340 {
        let script = PathScript::new([
            run_right(119),
            jump(20),
            run_right(120),
            run_right(107),
            wait(press - 347),
            jump(60),
            wait(400),
        ]);
        let hits = contacts(&room, arrival(&room, 0), &script);
        assert!(
            !hits.is_empty(),
            "a jump pressed at tick {press} under the pier clears it"
        );
    }
}

#[test]
fn the_piers_reach_the_ceiling_so_the_lane_is_the_only_way_up() {
    let room = piece(ROOM);
    let mut piers: Vec<_> = room
        .terrain
        .iter()
        .filter(|t| t.1 == room.bounds.1 && t.3 == 444.0)
        .collect();
    piers.sort_by(|a, b| a.0.total_cmp(&b.0));
    assert_eq!(piers.len(), 2, "two piers from the ceiling down to y 444");
    // The lane under them is 96 px clear: a jump rises 48, the enemy is 36 high.
    assert_eq!(room.floor_y - 444.0, 96.0);
    // The bay between them is open from the ceiling to the floor: nothing stands in it.
    let bay = (piers[0].0 + piers[0].2, piers[1].0);
    assert_eq!(bay, (752.0, 864.0));
    assert!(room
        .terrain
        .iter()
        .all(|t| t.0 + t.2 <= bay.0 || t.0 >= bay.1));
}

/// The top edge of the solid that starts at `x`.
fn top_at(room: &RoomLayout, x: f32) -> f32 {
    room.terrain
        .iter()
        .find(|t| t.0 == x)
        .unwrap_or_else(|| panic!("no solid starts at x {x}"))
        .1
}

#[test]
fn no_step_is_more_than_80_percent_of_the_jump_height() {
    let room = piece(ROOM);
    let limit = 0.8 * reach().jump_height;
    let (rubble, step, ledge, block) = (
        top_at(&room, 224.0),
        top_at(&room, 1200.0),
        top_at(&room, 1296.0),
        top_at(&room, 1568.0),
    );
    for (name, rise) in [
        ("the rubble", room.floor_y - rubble),
        ("the step", room.floor_y - step),
        ("the ledge from the step", step - ledge),
        ("the low block", ledge - block),
        ("the ledge from the floor", room.floor_y - ledge),
    ] {
        assert!(
            rise <= limit,
            "{name} rises {rise} px, the limit is {limit:.0}"
        );
    }
    assert_eq!(
        room.floor_y - ledge,
        128.0,
        "the largest, 79% of the jump height"
    );
}

#[test]
fn the_coins_lie_along_the_ledge() {
    let room = piece(ROOM);
    assert_eq!(room.items.len(), 7);
    assert!(room
        .items
        .iter()
        .all(|i| i.position.0 >= 1296.0 && i.position.1 < 412.0));
}
