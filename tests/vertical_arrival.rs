//! Arriving through a Top or a Bottom port (`exit_arrival`): the player has to be able to stay.
//! A body hanging just above a Bottom exit falls into it and is sent straight back, so the
//! arrival at a Bottom port rests beside the exit (or on a ledge over it); a Top port hangs just
//! under its exit and falls away from it. Played on the real `Player` with the path replay, on
//! rooms built in code and on dungeons the real generator builds from them.
mod support;

use hollow_steps::dungeon_gen::generate;
use hollow_steps::editor::RoomLayout;
use hollow_steps::exit_arrival::{arrival_error, arrival_next_to};
use hollow_steps::piece::PieceRole;
use hollow_steps::room::{RoomEdge, RoomId};
use hollow_steps::variety::generator::CountRange;
use hollow_steps::variety::GeneratorRules;
use support::path::*;
use support::pieces;

/// Two seconds of standing still at the replay's 120 Hz step.
const STAY: usize = 240;

/// A 960 x 540 room whose floor is its bottom edge, like every shipped room's. `slabs` raises
/// the floor on both sides of a 160 px gap (x 400 to 560), `ledge` adds a platform whose top is
/// at that height over the gap.
fn room(
    exits: &[(&str, usize)],
    slabs: bool,
    ledge: Option<f32>,
    role: Option<PieceRole>,
) -> RoomLayout {
    let exits: Vec<String> = exits
        .iter()
        .map(|(edge, target)| {
            format!(
                "(edge: {edge}, offset: 400.0, length: 160.0, target_room: Custom({target}), \
                 spawn: (480.0, 516.0))"
            )
        })
        .collect();
    let mut terrain = Vec::new();
    if slabs {
        terrain.push("(0.0, 480.0, 400.0, 60.0)".to_owned());
        terrain.push("(560.0, 480.0, 400.0, 60.0)".to_owned());
    }
    if let Some(top) = ledge {
        terrain.push(format!("(440.0, {top}, 80.0, 16.0)"));
    }
    let spawn_y = if slabs { 456.0 } else { 516.0 };
    let piece = match role {
        Some(role) => format!("Some((role: {}, weight: 3))", role.name()),
        None => "None".to_owned(),
    };
    let text = format!(
        "(bounds: (0.0, 0.0, 960.0, 540.0), floor_y: 540.0, spawn: (100.0, {spawn_y}), items: [], \
         exits: [{}], terrain: [{}], piece: {piece})",
        exits.join(", "),
        terrain.join(", ")
    );
    ron::from_str(&text).unwrap_or_else(|error| panic!("{text}: {error}"))
}

fn bottom_arrival(room: &RoomLayout) -> Arrival {
    Arrival::At(arrival_next_to(room, 0).expect("an arrival next to the Bottom exit"))
}

fn stand_still() -> PathScript {
    PathScript::new([wait(STAY)])
}

#[test]
fn arriving_at_a_bottom_port_beside_a_gap_rests_on_the_slab_and_stays() {
    let layout = room(&[("Bottom", 9)], true, None, None);
    let arrival = bottom_arrival(&layout);
    assert_blocked(&layout, arrival, &stand_still(), Target::Exit(0));
    // Resting on a slab top (480), not hanging in the gap: nothing to fall from.
    let played = replay(&layout, arrival, &stand_still());
    assert!(played.last().grounded, "{:?}", played.last());
    assert_eq!(played.last().position.y, 480.0 - 24.0);
}

#[test]
fn arriving_at_a_bottom_port_in_a_flat_room_rests_on_the_floor_beside_the_exit() {
    let layout = room(&[("Bottom", 9)], false, None, None);
    let arrival = bottom_arrival(&layout);
    assert_blocked(&layout, arrival, &stand_still(), Target::Exit(0));
    let played = replay(&layout, arrival, &stand_still());
    assert!(played.last().grounded);
    assert_eq!(played.last().position.y, 540.0 - 24.0);
}

/// A room whose whole bottom edge is the exit, with a ledge over it to stand on, if any.
fn all_exit(ledge: Option<f32>) -> RoomLayout {
    let terrain = ledge.map_or(String::new(), |top| format!("(440.0, {top}, 80.0, 16.0)"));
    let text = format!(
        "(bounds: (0.0, 0.0, 960.0, 540.0), floor_y: 540.0, spawn: (480.0, 516.0), items: [], \
         exits: [(edge: Bottom, offset: 0.0, length: 960.0, target_room: Custom(9), \
         spawn: (480.0, 516.0))], terrain: [{terrain}])"
    );
    ron::from_str(&text).unwrap_or_else(|error| panic!("{text}: {error}"))
}

#[test]
fn a_ledge_over_a_bottom_port_is_a_landing_for_the_arrival() {
    let layout = all_exit(Some(400.0));
    let at = arrival_next_to(&layout, 0).unwrap();
    assert_eq!(arrival_error(&layout, at), None);
    assert_blocked(&layout, Arrival::At(at), &stand_still(), Target::Exit(0));
    let played = replay(&layout, Arrival::At(at), &stand_still());
    assert!(played.last().grounded, "{:?}", played.last());
    assert_eq!(played.last().position.y, 400.0 - 24.0);
}

#[test]
fn the_player_still_falls_into_a_bottom_exit_and_jumps_into_a_top_exit() {
    // The way out is unchanged: only the way in moved.
    let down = room(&[("Bottom", 9)], true, None, None);
    let walk_off = PathScript::new([run_right(200), wait(60)]);
    assert_reaches(
        &down,
        Arrival::At((100.0, 456.0).into()),
        &walk_off,
        Target::Exit(0),
    );
    let up = room(&[("Top", 9)], false, Some(200.0), None);
    let hop = PathScript::new([jump(60), wait(60)]);
    assert_reaches(
        &up,
        Arrival::At((480.0, 176.0).into()),
        &hop,
        Target::Exit(0),
    );
}

#[test]
fn arriving_at_a_top_port_hangs_under_the_exit_and_falls_away_from_it() {
    let layout = room(&[("Top", 9)], true, None, None);
    let at = arrival_next_to(&layout, 0).unwrap();
    assert!(at.y < 100.0, "just under the top edge: {at:?}");
    assert_blocked(&layout, Arrival::At(at), &stand_still(), Target::Exit(0));
}

#[test]
fn a_bottom_port_with_no_room_to_stand_is_refused_not_given_a_bouncing_arrival() {
    // The whole bottom edge is the exit and nothing hangs over it.
    let error = arrival_next_to(&all_exit(None), 0).unwrap_err();
    assert!(error.contains("no free spot"), "{error}");
}

fn rules(mirror_percent: f32) -> GeneratorRules {
    GeneratorRules {
        enabled: true,
        rooms: CountRange { min: 3, max: 3 },
        spine: CountRange { min: 3, max: 3 },
        keys: CountRange { min: 0, max: 0 },
        charms: CountRange { min: 0, max: 0 },
        loops: CountRange { min: 0, max: 0 },
        mirror_percent,
        side_lock_percent: 0.0,
        attempts: 50,
    }
}

#[test]
fn a_generated_vertical_dungeon_never_bounces_the_player_back_through_a_port() {
    // Start (Bottom) - Middle (Top, Bottom) - Boss (Top): both links are vertical.
    let pool = vec![
        (
            RoomId::Custom(1),
            room(&[("Bottom", 50)], true, None, Some(PieceRole::Start)),
        ),
        (
            RoomId::Custom(2),
            room(
                &[("Top", 51), ("Bottom", 52)],
                true,
                Some(400.0),
                Some(PieceRole::Middle),
            ),
        ),
        (
            RoomId::Custom(3),
            room(&[("Top", 53)], true, Some(200.0), Some(PieceRole::Boss)),
        ),
    ];
    let mut bottoms = 0;
    for seed in 0..40 {
        let mirrored = if seed % 2 == 0 { 0.0 } else { 100.0 };
        let plan = generate(
            &pool,
            &pieces::hub(),
            &pieces::config(),
            &rules(mirrored),
            seed,
        )
        .unwrap_or_else(|error| panic!("seed {seed}: {error}"));
        for from in &plan.rooms {
            for exit in &from.layout.exits {
                let Some(to) = plan.rooms.iter().find(|r| r.instance == exit.target_room) else {
                    continue;
                };
                // Where the player lands in `to`, and whether any of its exits is touched.
                for (index, other) in to.layout.exits.iter().enumerate() {
                    if other.edge == RoomEdge::Bottom && exit.edge == RoomEdge::Top {
                        bottoms += 1;
                    }
                    assert_blocked(
                        &to.layout,
                        Arrival::of(exit),
                        &stand_still(),
                        Target::Exit(index),
                    );
                }
            }
        }
    }
    assert!(
        bottoms > 0,
        "the pool must have produced Top-to-Bottom links"
    );
}
