//! Path scripts for Spitter Run (`assets/rooms/room_124.ron`): a port at each end of the floor, a
//! block and a ledge with the perched Spitter over the western half, the floor Spitter and a ledge
//! of coins east of it. The replay plays no enemies, so the shot tests build the room's two real
//! Spitters and step them beside a player. What a Spitter does is tested on a fixture in
//! `tests/enemy_spitter.rs`.
use std::path::Path;

use hollow_steps::editor::RoomLayout;
use hollow_steps::editor_files::read_document;
use hollow_steps::enemy::{Enemy, EnemyDefinitions};
use hollow_steps::exit_arrival::arrival_next_to;
use hollow_steps::piece::PieceRole;
use hollow_steps::room::{load_room_enemies, RoomEdge};
use hollow_steps::timestep::FIXED_STEP_SECONDS;
use macroquad::math::Vec2;

use crate::pieces_corridors::{arrival, on_ledge, piece};
use crate::support::path::*;

const ROOM: u32 = 124;
const BODY: Vec2 = Vec2::new(32.0, 48.0);
/// A player's center standing on the floor.
const FLOOR_Y: f32 = 516.0;

fn room_path() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("assets")
        .join("rooms")
        .join(format!("room_{ROOM}.ron"))
}

fn spitters(room: &RoomLayout) -> Vec<Enemy> {
    let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
    let definitions = EnemyDefinitions::load(&assets).expect("enemy definitions");
    load_room_enemies(&room_path(), &definitions, room.world_bounds()).expect("room enemies")
}

/// From the Left port (or the spawn) to the Right one: over the block and along the floor.
fn east() -> PathScript {
    PathScript::new([run_right(220), jump(40), run_right(900)])
}

/// From the Right port to the Left one: along the floor and over the block, taking off short of
/// the perched Spitter's ledge.
fn west() -> PathScript {
    PathScript::new([run_left(644), jump(40), run_left(500)])
}

#[test]
fn it_is_a_middle_piece_of_weight_three_with_two_ports_and_no_slot() {
    let room = piece(ROOM);
    let mark = room.piece.expect("room_124 is a piece");
    assert_eq!(mark.role, PieceRole::Middle);
    assert_eq!(mark.weight, 3);
    assert!(room.slots.is_empty());
    assert!(room.hazards.is_empty());
    assert_eq!((room.bounds.2, room.bounds.3), (1920.0, 540.0));
    let edges: Vec<RoomEdge> = room.exits.iter().map(|exit| exit.edge).collect();
    assert_eq!(edges, [RoomEdge::Left, RoomEdge::Right]);
    assert!(room
        .exits
        .iter()
        .all(|e| e.locked_by.is_none() && e.door.is_none()));
}

#[test]
fn it_holds_two_spitters_on_different_heights() {
    let document = read_document(&room_path()).expect("the room file");
    let names: Vec<&str> = document
        .enemies
        .iter()
        .map(|enemy| enemy.definition.as_str())
        .collect();
    assert_eq!(names, ["spitter", "spitter_perched"]);
    let built = spitters(&piece(ROOM));
    assert!(built[0].position().y - built[1].position().y > BODY.y);
}

#[test]
fn each_port_and_the_spawn_lead_to_the_other_port() {
    let room = piece(ROOM);
    assert_reaches(&room, arrival(&room, 0), &east(), Target::Exit(1));
    assert_reaches(&room, arrival(&room, 1), &west(), Target::Exit(0));
    assert_reaches(&room, Arrival::Spawn, &east(), Target::Exit(1));
}

#[test]
fn both_coin_ledges_are_reached_from_both_ports() {
    let room = piece(ROOM);
    let perch = on_ledge(736.0, 160.0, 412.0);
    let lookout = on_ledge(1360.0, 128.0, 412.0);
    // A jump step is its one press: the runs after it hold the button and carry the player.
    // Left to the perch: onto the block, then across to the ledge.
    let script = PathScript::new([
        run_right(220),
        jump(40),
        run_right(55),
        wait(90),
        run_right(20),
        jump(40),
        run_right(120),
        wait(90),
    ]);
    assert_reaches(&room, arrival(&room, 0), &script, perch);
    let script = PathScript::new([run_left(475), jump(60), run_left(100), wait(90)]);
    assert_reaches(&room, arrival(&room, 1), &script, perch);
    let script = PathScript::new([
        run_right(220),
        jump(40),
        run_right(430),
        jump(60),
        run_right(99),
        wait(90),
    ]);
    assert_reaches(&room, arrival(&room, 0), &script, lookout);
    let script = PathScript::new([run_left(153), jump(60), run_left(90), wait(90)]);
    assert_reaches(&room, arrival(&room, 1), &script, lookout);
}

/// Every place a shot gets to while the player stands, in turn, along the floor and on the
/// ledges, and how far from the Spitter the player was when each warning began.
#[test]
fn no_shot_comes_near_an_arrival_and_every_warning_starts_on_screen() {
    let room = piece(ROOM);
    let arrivals: Vec<Vec2> = (0..2)
        .map(|port| arrival_next_to(&room, port).expect("an arrival"))
        .collect();
    let stands = (16..1_920)
        .step_by(48)
        .flat_map(|x| [Vec2::new(x as f32, FLOOR_Y), Vec2::new(x as f32, 388.0)]);
    let mut shots = 0;
    for player in stands {
        for mut enemy in spitters(&room) {
            let mut warned = false;
            for _ in 0..720 {
                enemy.update_with_player_size(
                    player,
                    BODY,
                    FIXED_STEP_SECONDS,
                    room.world_bounds(),
                );
                let warning = enemy.behavior().warning(enemy.size()).is_some();
                if warning && !warned {
                    // Some of it is on screen even with the camera looking 64 px the other way:
                    // half a view, less that, plus the Spitter's half width.
                    let apart = (player.x - enemy.position().x).abs();
                    assert!(
                        apart < 480.0 - 64.0 + 18.0,
                        "unseen at {player:?}: {apart} away"
                    );
                }
                warned = warning;
                for shot in enemy.behavior().projectiles() {
                    shots += 1;
                    for arrival in &arrivals {
                        // Body edge to shot edge: more than two player widths.
                        let gap = (shot.position.x - arrival.x).abs() - 7.0 - BODY.x / 2.0;
                        assert!(gap > 2.0 * BODY.x, "a shot {gap} from {arrival:?}");
                    }
                }
            }
        }
    }
    assert!(shots > 0, "nothing fired");
}

#[test]
fn neither_fires_at_a_player_who_has_just_arrived() {
    let room = piece(ROOM);
    for port in 0..2 {
        let player = arrival_next_to(&room, port).expect("an arrival");
        for mut enemy in spitters(&room) {
            for _ in 0..720 {
                enemy.update_with_player_size(
                    player,
                    BODY,
                    FIXED_STEP_SECONDS,
                    room.world_bounds(),
                );
            }
            assert!(enemy.behavior().projectiles().is_empty(), "port {port}");
            assert!(!enemy.touches(player, BODY), "port {port}");
        }
    }
}
