//! Path scripts for Brute Hall (`assets/rooms/room_123.ron`): a port at each end of the floor, a
//! plinth on either side of the middle and the Brute pacing between them from tier 1. Without it
//! (tier 0) the scripts alone are the room. The replay plays no enemies, so the enemy tests build
//! the room's real Brute and step it on the room's terrain beside the player. What the Brute
//! itself does is tested on a fixture in `tests/enemy_brute.rs`.
use std::path::Path;

use hollow_steps::editor::RoomLayout;
use hollow_steps::editor_files::read_document;
use hollow_steps::enemy::{Enemy, EnemyDefinitions};
use hollow_steps::exit_arrival::arrival_next_to;
use hollow_steps::piece::PieceRole;
use hollow_steps::room::{load_room_enemies, RoomEdge};
use hollow_steps::terrain::Terrain;
use hollow_steps::timestep::FIXED_STEP_SECONDS;
use macroquad::math::Vec2;

use crate::pieces_corridors::{arrival, on_ledge, piece, reach};
use crate::support::path::*;

const ROOM: u32 = 123;
const BODY: Vec2 = Vec2::new(32.0, 48.0);

fn room_path() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("assets")
        .join("rooms")
        .join(format!("room_{ROOM}.ron"))
}

/// The room's one enemy and its terrain.
fn brute(room: &RoomLayout) -> (Enemy, Terrain) {
    let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
    let definitions = EnemyDefinitions::load(&assets).expect("enemy definitions");
    let mut enemies =
        load_room_enemies(&room_path(), &definitions, room.world_bounds()).expect("room enemies");
    assert_eq!(enemies.len(), 1, "one enemy");
    (enemies.remove(0), Terrain::from_tuples(&room.terrain))
}

/// What the Brute does to a player who follows `script`: the ticks on which it touches the
/// player and on which its slam connects.
struct Meeting {
    touched: Vec<usize>,
    slammed: Vec<usize>,
}

fn meet(room: &RoomLayout, from: Arrival, script: &PathScript) -> Meeting {
    let played = replay(room, from, script);
    let (mut enemy, terrain) = brute(room);
    let mut meeting = Meeting {
        touched: Vec::new(),
        slammed: Vec::new(),
    };
    for sample in &played.samples {
        let player = sample.position;
        enemy.update_with_terrain(
            player,
            BODY,
            FIXED_STEP_SECONDS,
            room.world_bounds(),
            &terrain,
        );
        if enemy.touches(player, BODY) {
            meeting.touched.push(sample.tick);
        }
        if enemy.attack_hit(player, BODY).is_some() {
            meeting.slammed.push(sample.tick);
        }
    }
    meeting
}

/// Right (or left) over both plinths to the other port, on a floor with nothing on it.
fn walk(right: bool) -> PathScript {
    let run = if right { run_right } else { run_left };
    PathScript::new([run(200), jump(40), run(600), jump(40), run(260)])
}

/// Onto the near plinth, a wait of `delay` ticks there (how a player picks its moment), then at
/// the Brute: `run_ticks` toward it, a jump, over the far plinth and out.
fn over_the_brute(right: bool, delay: usize, run_ticks: usize) -> PathScript {
    let run = if right { run_right } else { run_left };
    PathScript::new([
        run(200),
        jump(40),
        run(70),
        wait(150 + delay),
        run(run_ticks),
        jump(90),
        run(400),
        jump(40),
        run(400),
    ])
}

#[test]
fn it_is_a_middle_piece_of_weight_two_with_two_ports_and_no_slot() {
    let room = piece(ROOM);
    let mark = room.piece.expect("room_123 is a piece");
    assert_eq!(mark.role, PieceRole::Middle);
    assert_eq!(mark.weight, 2);
    assert!(room.slots.is_empty());
    assert!(room.hazards.is_empty());
    assert_eq!((room.bounds.2, room.bounds.3), (1440.0, 540.0));
    let edges: Vec<RoomEdge> = room.exits.iter().map(|exit| exit.edge).collect();
    assert_eq!(edges, [RoomEdge::Left, RoomEdge::Right]);
    assert!(room
        .exits
        .iter()
        .all(|e| e.locked_by.is_none() && e.door.is_none()));
}

#[test]
fn it_holds_one_brute_from_tier_one_well_away_from_both_arrival_areas() {
    let document = read_document(&room_path()).expect("the room file");
    assert_eq!(document.enemies.len(), 1);
    let enemy = &document.enemies[0];
    assert_eq!(enemy.definition, "brute");
    assert_eq!(enemy.min_tier, 1, "an empty hall at tier 0");
    let room = piece(ROOM);
    let west = arrival_next_to(&room, 0).expect("an arrival").x;
    let east = arrival_next_to(&room, 1).expect("an arrival").x;
    // Body centers: the box is 56 wide.
    assert!(enemy.patrol_left - 28.0 - (west + 16.0) >= 2.0 * BODY.x);
    assert!(east - 16.0 - (enemy.patrol_right + 28.0) >= 2.0 * BODY.x);
}

#[test]
fn each_port_and_the_spawn_lead_to_the_other_port() {
    let room = piece(ROOM);
    assert_reaches(&room, arrival(&room, 0), &walk(true), Target::Exit(1));
    assert_reaches(&room, arrival(&room, 1), &walk(false), Target::Exit(0));
    assert_reaches(&room, Arrival::Spawn, &walk(true), Target::Exit(1));
}

#[test]
fn each_plinth_is_an_easy_step_and_is_out_of_the_brutes_reach() {
    let room = piece(ROOM);
    assert!(room.floor_y - 444.0 <= 0.8 * reach().jump_height);
    for (port, x, right) in [(0, 240.0, true), (1, 1072.0, false)] {
        let run = if right { run_right } else { run_left };
        // Up onto the plinth and a long wait there, half a minute.
        let script = PathScript::new([run(200), jump(40), run(70), wait(3_600)]);
        let from = arrival(&room, port);
        assert_reaches(&room, from, &script, on_ledge(x, 128.0, 444.0));
        let meeting = meet(&room, from, &script);
        assert!(meeting.touched.is_empty(), "port {port}");
        assert!(meeting.slammed.is_empty(), "port {port}");
    }
}

#[test]
fn walking_into_it_is_punished() {
    let room = piece(ROOM);
    for (port, right) in [(0, true), (1, false)] {
        let meeting = meet(&room, arrival(&room, port), &walk(right));
        assert!(!meeting.touched.is_empty(), "port {port}");
    }
}

#[test]
fn a_jump_takes_the_player_past_it_from_either_port_whenever_they_come() {
    // Off the near plinth, at the Brute, one jump. At every point of its patrol there is a run of
    // take-off moments, a quarter second or more wide, that gets past untouched and out.
    let room = piece(ROOM);
    for (port, right) in [(0, true), (1, false)] {
        let from = arrival(&room, port);
        for delay in (0..960).step_by(240) {
            let (mut window, mut widest) = (0, 0);
            for run_ticks in (8..320).step_by(8) {
                let script = over_the_brute(right, delay, run_ticks);
                let meeting = meet(&room, from, &script);
                let clean = meeting.touched.is_empty()
                    && meeting.slammed.is_empty()
                    && check_reaches(&room, from, &script, Target::Exit(1 - port)).is_ok();
                window = if clean { window + 8 } else { 0 };
                widest = widest.max(window);
            }
            assert!(
                widest >= 32,
                "port {port}, delay {delay}: a window of {widest} ticks"
            );
        }
    }
}
