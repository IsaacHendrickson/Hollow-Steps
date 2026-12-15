//! Path scripts for Swoop Gallery (`assets/rooms/room_122.ron`): a balcony with a port at each
//! end, stairs down into a flat court, two coin ledges over each stair and the Swooper in the
//! middle. The path replay plays no enemies, so the placement tests build the room's real
//! Swooper from the shipped definition and step it on the room's own terrain beside the player.
//! What the Swooper itself does is tested on a fixture in `tests/enemy_swooper.rs`.
use std::path::Path;

use hollow_steps::editor::RoomLayout;
use hollow_steps::enemy::{Enemy, EnemyDefinitions};
use hollow_steps::exit_arrival::arrival_next_to;
use hollow_steps::piece::PieceRole;
use hollow_steps::room::{load_room_enemies, RoomEdge};
use hollow_steps::terrain::Terrain;
use hollow_steps::timestep::FIXED_STEP_SECONDS;
use macroquad::math::{Rect, Vec2};

use crate::pieces_corridors::{arrival, on_ledge, piece, reach};
use crate::support::path::*;

const ROOM: u32 = 122;
const BODY: Vec2 = Vec2::new(32.0, 48.0);
/// The player's center standing on the court floor.
const COURT: f32 = 1056.0;
const PERCH: f32 = 960.0;

/// The room's one enemy and its terrain.
fn swooper(room: &RoomLayout) -> (Enemy, Terrain) {
    let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
    let definitions = EnemyDefinitions::load(&assets).expect("enemy definitions");
    let path = assets.join("rooms").join(format!("room_{ROOM}.ron"));
    let mut enemies =
        load_room_enemies(&path, &definitions, room.world_bounds()).expect("room enemies");
    assert_eq!(enemies.len(), 1, "one enemy");
    (enemies.remove(0), Terrain::from_tuples(&room.terrain))
}

fn step(enemy: &mut Enemy, room: &RoomLayout, terrain: &Terrain, player: Vec2) {
    enemy.update_with_terrain(
        player,
        BODY,
        FIXED_STEP_SECONDS,
        room.world_bounds(),
        terrain,
    );
}

fn state(enemy: &Enemy) -> String {
    enemy.behavior().state_name().to_owned()
}

fn body_of(enemy: &Enemy) -> Rect {
    let (p, s) = (enemy.position(), enemy.size());
    Rect::new(p.x - s.x / 2.0, p.y - s.y / 2.0, s.x, s.y)
}

/// From the Left port to the Right port: down the stairs, over the court, up the other side.
fn to_the_right() -> PathScript {
    PathScript::new([
        run_right(1000),
        jump(60),
        run_right(90),
        jump(60),
        run_right(90),
        jump(60),
        run_right(120),
    ])
}

/// The same way back.
fn to_the_left() -> PathScript {
    PathScript::new([
        run_left(1000),
        jump(60),
        run_left(90),
        jump(60),
        run_left(90),
        jump(60),
        run_left(120),
    ])
}

#[test]
fn it_is_a_middle_piece_of_weight_two_with_two_ports_and_no_slot() {
    let room = piece(ROOM);
    let mark = room.piece.expect("room_122 is a piece");
    assert_eq!(mark.role, PieceRole::Middle);
    assert_eq!(mark.weight, 2);
    assert!(room.slots.is_empty());
    assert!(room.hazards.is_empty());
    assert_eq!((room.bounds.2, room.bounds.3), (1920.0, 1080.0));
    let edges: Vec<RoomEdge> = room.exits.iter().map(|exit| exit.edge).collect();
    assert_eq!(edges, [RoomEdge::Left, RoomEdge::Right]);
    assert!(room
        .exits
        .iter()
        .all(|e| e.locked_by.is_none() && e.door.is_none()));
}

#[test]
fn each_port_and_the_spawn_lead_to_the_other_port() {
    let room = piece(ROOM);
    assert_reaches(&room, arrival(&room, 0), &to_the_right(), Target::Exit(1));
    assert_reaches(&room, arrival(&room, 1), &to_the_left(), Target::Exit(0));
    assert_reaches(&room, Arrival::Spawn, &to_the_right(), Target::Exit(1));
}

#[test]
fn each_balcony_climbs_to_its_two_coin_ledges() {
    let room = piece(ROOM);
    let low = PathScript::new([run_right(30), jump(60), run_right(62), wait(90)]);
    assert_reaches(
        &room,
        arrival(&room, 0),
        &low,
        on_ledge(176.0, 112.0, 568.0),
    );
    let high = PathScript::new([
        run_right(30),
        jump(60),
        run_right(62),
        wait(90),
        run_left(12),
        jump(60),
        run_left(80),
        wait(90),
    ]);
    assert_reaches(&room, arrival(&room, 0), &high, on_ledge(0.0, 96.0, 440.0));

    let low = PathScript::new([run_left(30), jump(60), run_left(62), wait(90)]);
    assert_reaches(
        &room,
        arrival(&room, 1),
        &low,
        on_ledge(1632.0, 112.0, 568.0),
    );
    let high = PathScript::new([
        run_left(30),
        jump(60),
        run_left(62),
        wait(90),
        run_right(12),
        jump(60),
        run_right(80),
        wait(90),
    ]);
    assert_reaches(
        &room,
        arrival(&room, 1),
        &high,
        on_ledge(1824.0, 96.0, 440.0),
    );
}

#[test]
fn no_step_is_more_than_80_percent_of_the_jump_height() {
    let room = piece(ROOM);
    let limit = 0.8 * reach().jump_height;
    for (name, from, to) in [
        ("floor to step", room.floor_y, 952.0),
        ("step to step", 952.0, 824.0),
        ("step to balcony", 824.0, 696.0),
        ("balcony to ledge", 696.0, 568.0),
        ("ledge to high ledge", 568.0, 440.0),
    ] {
        assert!(from - to <= limit, "{name}: {} over {limit}", from - to);
    }
}

#[test]
fn the_swooper_perches_in_the_middle_and_is_asleep_when_the_player_arrives() {
    let room = piece(ROOM);
    for port in 0..2 {
        let (mut enemy, terrain) = swooper(&room);
        let at = arrival_next_to(&room, port).expect("an arrival");
        for _ in 0..1_200 {
            step(&mut enemy, &room, &terrain, at);
        }
        assert_eq!(state(&enemy), "roost");
        assert_eq!(enemy.position().x, PERCH);
        assert_eq!(body_of(&enemy).bottom(), room.floor_y);
    }
}

#[test]
fn however_the_player_leads_it_the_swooper_stays_clear_of_both_arrival_areas() {
    // The strongest lure: the player is wherever it likes, as far toward a port as still keeps
    // the Swooper interested, on the court and on the stairs and balconies.
    let room = piece(ROOM);
    let arrivals = [0, 1].map(|port| arrival_next_to(&room, port).expect("an arrival").x);
    let clear =
        (arrivals[0] + BODY.x / 2.0 + 2.0 * BODY.x)..(arrivals[1] - BODY.x / 2.0 - 2.0 * BODY.x);
    for toward in [-1.0, 1.0] {
        for (lead, height) in [
            (280.0, COURT),
            (400.0, COURT),
            (400.0, 800.0),
            (250.0, 672.0),
        ] {
            let (mut enemy, terrain) = swooper(&room);
            let mut dives = 0;
            for _ in 0..8_000 {
                let before = state(&enemy);
                let player = if before == "roost" {
                    Vec2::new(PERCH + toward * 250.0, COURT)
                } else {
                    Vec2::new(
                        (enemy.position().x + toward * lead).clamp(16.0, 1904.0),
                        height,
                    )
                };
                step(&mut enemy, &room, &terrain, player);
                if before != "dive" && state(&enemy) == "dive" {
                    dives += 1;
                }
                let body = body_of(&enemy);
                assert!(
                    clear.start < body.x && body.right() < clear.end,
                    "lead {lead} toward {toward} at {height}: {body:?}"
                );
            }
            assert!(dives > 0 || lead > 300.0, "lead {lead} at {height}");
        }
    }
}

#[test]
fn a_player_who_runs_straight_through_from_either_port_is_not_touched() {
    let room = piece(ROOM);
    for (port, script) in [(0, to_the_right()), (1, to_the_left())] {
        let played = replay(&room, arrival(&room, port), &script);
        let (mut enemy, terrain) = swooper(&room);
        for sample in &played.samples {
            step(&mut enemy, &room, &terrain, sample.position);
            assert!(
                !enemy.touches(sample.position, BODY),
                "port {port}, tick {}: player {:?}, swooper {:?}",
                sample.tick,
                sample.position,
                enemy.position()
            );
        }
    }
}
