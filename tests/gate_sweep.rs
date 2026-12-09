//! The gate sweep (`tests/support/path/sweep.rs`), on rooms built in code: a family of jump scripts
//! that finds a way to a target or finds none, and the check that a gate still holds with every
//! move speed buff at its maximum. Every number that depends on the player comes from the real
//! reach code at the shipped tuning (`Reach::of`), so a retuned player does not break these.
mod support;

use hollow_steps::ability::Ability;
use hollow_steps::editor::{ExitPlacement, RoomLayout};
use hollow_steps::player::PlayerConfig;
use hollow_steps::reach::{buffed_player, Reach};
use hollow_steps::room::{RoomEdge, RoomId};
use hollow_steps::tuning::TuningConfig;
use hollow_steps::upgrades::MaxTotals;
use hollow_steps::vitals::VitalsConfig;
use support::path::*;

/// Where the platform the player starts on ends.
const EDGE: f32 = 400.0;
/// The top of the platforms; a standing player's center is half its height above.
const TOP: f32 = 600.0;
const START_X: f32 = 100.0;
const STAND_Y: f32 = TOP - 24.0;
const WIDTH: f32 = 1600.0;

fn exit(edge: RoomEdge, offset: f32) -> ExitPlacement {
    ExitPlacement {
        edge,
        offset,
        length: 96.0,
        target_room: RoomId::First,
        spawn: (START_X, STAND_Y),
        door: None,
        locked_by: None,
    }
}

/// A room 1600 px wide and 1000 tall (a pit 400 px deep, more than a jump rises), these solids,
/// and an exit on the right wall standing on a surface at `top`.
fn room_with(terrain: &[(f32, f32, f32, f32)], top: f32) -> RoomLayout {
    let mut room: RoomLayout = ron::from_str(&format!(
        "(bounds: (0.0, 0.0, {WIDTH}, 1000.0), floor_y: 1000.0, spawn: ({START_X}, {STAND_Y}), \
         items: [], exits: [])"
    ))
    .unwrap();
    room.terrain = terrain.to_vec();
    room.exits = vec![exit(RoomEdge::Right, top - 96.0)];
    room.validate_geometry().expect("the fixture room is valid");
    room
}

/// Two platforms with a gap of `gap` px between them; the exit is on the far one.
fn gap_room(gap: f32) -> RoomLayout {
    room_with(
        &[
            (0.0, TOP, EDGE, 400.0),
            (EDGE + gap, TOP, WIDTH - EDGE - gap, 400.0),
        ],
        TOP,
    )
}

/// A floor and, from x 700 on, a ledge `rise` px above it; the exit is on the ledge.
fn ledge_room(rise: f32) -> RoomLayout {
    let top = TOP - rise;
    room_with(
        &[
            (0.0, TOP, WIDTH, 400.0),
            (700.0, top, WIDTH - 700.0, 1000.0 - top),
        ],
        top,
    )
}

fn base() -> PlayerConfig {
    PlayerConfig::default()
}

/// Every move speed buff at its maximum, from reach's own helper: a +30% upgrade total.
fn buffed() -> PlayerConfig {
    let vitals = VitalsConfig::from_ron(include_str!("fixtures/vitals.ron")).unwrap();
    let upgrades = MaxTotals {
        move_speed_percent: 30.0,
        ..MaxTotals::default()
    };
    buffed_player(&TuningConfig::default(), &vitals, &[], &upgrades)
}

fn holding(abilities: &[Ability]) -> Loadout {
    Loadout {
        abilities: abilities.to_vec(),
        keys: Vec::new(),
    }
}

/// A gap only a dash crosses: past the best jump with every buff, inside the dash jump.
fn dash_gap() -> f32 {
    (Reach::of(&buffed()).jump_distance + Reach::of(&base()).dash_jump_distance) / 2.0
}

#[test]
fn a_gap_past_the_maxed_jump_and_inside_the_dash_reach_is_held() {
    let (gap, max) = (dash_gap(), Reach::of(&buffed()));
    assert!(max.jump_distance + 40.0 < gap, "the fixture needs a margin");
    let room = gap_room(gap);
    let check = check_gate_holds_at_max_buffs(
        &room,
        Arrival::Spawn,
        Target::Exit(0),
        Ability::Dash,
        &buffed(),
    );
    let GateCheck::Held { with, without } = &check else {
        panic!("{}", check.report(Ability::Dash.into()));
    };
    // With everything the way over is a dash, at base stats...
    let found = with.found.as_ref().expect("a way with Dash");
    assert!(matches!(found.member.variant, Variant::Dash { .. }));
    // ...and with no ability at maximum buffs every script of the family fails, though the best
    // jump of the family comes within a few percent of the one `Reach` measures.
    assert!(without.found.is_none());
    assert_eq!(without.tried, without.family);
    let reach = max.jump_distance;
    assert!(
        (0.97 * reach..=1.03 * reach).contains(&without.longest_jump),
        "{} px against reach {reach}",
        without.longest_jump
    );
    assert_eq!(check.label(), "held");
    // The same, by hand: Dash alone gets there at base stats, nothing does at maximum buffs.
    let dash_only = holding(&[Ability::Dash]);
    let script = sweep_reaches(&room, Arrival::Spawn, Target::Exit(0), &dash_only, &base())
        .expect("a script with Dash");
    assert!(sweep_reaches(
        &room,
        Arrival::Spawn,
        Target::Exit(0),
        &Loadout::default(),
        &buffed()
    )
    .is_none());
    // The script is a path like any other: it replays, and it needs the Dash.
    assert_blocked_without(
        &room,
        Arrival::Spawn,
        &script,
        Target::Exit(0),
        Ability::Dash,
    );
}

#[test]
fn a_gap_the_maxed_jump_crosses_is_not_held_and_says_how_far_the_sweep_got() {
    let max = Reach::of(&buffed());
    let gap = max.jump_distance * 0.75;
    let room = gap_room(gap);
    let check = check_gate_holds_at_max_buffs(
        &room,
        Arrival::Spawn,
        Target::Exit(0),
        Ability::Dash,
        &buffed(),
    );
    let GateCheck::NotHeld { without, .. } = &check else {
        panic!("{}", check.report(Ability::Dash.into()));
    };
    let found = without.found.as_ref().expect("a plain jump crosses");
    assert_eq!(found.member.variant, Variant::Plain);
    assert!(without.longest_jump >= gap, "{} px", without.longest_jump);
    let text = check.report(Ability::Dash.into());
    assert!(text.starts_with("not held"), "{text}");
    assert!(text.contains("a plain jump"), "{text}");
}

#[test]
#[should_panic(expected = "Reach::of(buffed): jump")]
fn the_assert_form_panics_with_the_reach_numbers_when_a_gate_is_not_held() {
    let room = gap_room(Reach::of(&buffed()).jump_distance * 0.75);
    assert_gate_holds_at_max_buffs(
        &room,
        Arrival::Spawn,
        Target::Exit(0),
        Ability::Dash,
        &buffed(),
    );
}

#[test]
fn a_crossing_the_family_cannot_solve_is_not_covered_and_not_a_failure() {
    let room = gap_room(Reach::of(&base()).dash_jump_distance * 1.8);
    let check = assert_gate_holds_at_max_buffs(
        &room,
        Arrival::Spawn,
        Target::Exit(0),
        Ability::Dash,
        &buffed(),
    );
    let GateCheck::NotCovered { with } = &check else {
        panic!("{}", check.report(Ability::Dash.into()));
    };
    assert!(with.found.is_none());
    assert_eq!(with.tried, with.family, "the whole family was played");
    assert_eq!(check.label(), "not covered");
    assert!(check
        .report(Ability::Dash.into())
        .starts_with("not covered"));
}

#[test]
fn a_ledge_between_the_plain_jump_and_the_double_jump_is_held() {
    let reach = Reach::of(&base());
    let (plain, double) = (reach.jump_height, reach.double_jump_height);
    assert!(plain + 40.0 < double, "the fixture needs a margin");
    let room = ledge_room((plain + double) / 2.0);
    let check = check_gate_holds_at_max_buffs(
        &room,
        Arrival::Spawn,
        Target::Exit(0),
        Ability::DoubleJump,
        &buffed(),
    );
    let GateCheck::Held { with, .. } = &check else {
        panic!("{}", check.report(Ability::DoubleJump.into()));
    };
    let found = with.found.as_ref().expect("a way with the air jump");
    assert!(matches!(found.member.variant, Variant::AirJump { .. }));
    // No buff adds height, and a dash adds none either: it does not get up there.
    assert!(
        sweep_reaches(
            &room,
            Arrival::Spawn,
            Target::Exit(0),
            &holding(&[Ability::Dash]),
            &buffed()
        )
        .is_none(),
        "a dash adds no height"
    );
}

#[test]
fn the_sweep_is_deterministic() {
    let room = gap_room(dash_gap());
    let dash_only = holding(&[Ability::Dash]);
    let run = || sweep(&room, Arrival::Spawn, Target::Exit(0), &dash_only, &base());
    let (a, b) = (run(), run());
    let (found_a, found_b) = (a.found.as_ref().unwrap(), b.found.as_ref().unwrap());
    assert_eq!(found_a.member, found_b.member);
    assert_eq!(found_a.script.steps, found_b.script.steps);
    assert_eq!(found_a.tick, found_b.tick);
    assert_eq!(
        (a.tried, a.family, a.natural),
        (b.tried, b.family, b.natural)
    );
    // A sweep that finds nothing plays the same scripts in the same order, so it ends alike.
    let nothing = || {
        sweep(
            &room,
            Arrival::Spawn,
            Target::Exit(0),
            &Loadout::default(),
            &base(),
        )
    };
    let (a, b) = (nothing(), nothing());
    assert!(a.found.is_none() && b.found.is_none());
    assert_eq!((a.tried, a.longest_jump), (b.tried, b.longest_jump));
}

#[test]
fn a_family_over_the_cap_is_widened_never_cut_short() {
    let room = gap_room(Reach::of(&base()).dash_jump_distance * 1.8);
    let both = holding(Ability::ALL);
    let big = sweep(&room, Arrival::Spawn, Target::Exit(0), &both, &base());
    assert!(big.natural > MAX_SCRIPTS, "{} scripts", big.natural);
    assert!(big.family <= MAX_SCRIPTS && big.widen > 1);
    assert_eq!(big.tried, big.family);
    // The jump-only family is small enough to be played whole, one tick of run at a time.
    let small = sweep(
        &room,
        Arrival::Spawn,
        Target::Exit(0),
        &Loadout::default(),
        &base(),
    );
    assert!(small.natural <= MAX_SCRIPTS);
    assert_eq!((small.widen, small.family), (1, small.natural));
}

#[test]
fn the_family_runs_both_ways_and_an_area_is_reached_by_standing_in_it() {
    // From the far platform, with the exit on its right wall, the way is to the right...
    let room = gap_room(dash_gap() / 2.0);
    let there = Arrival::At(macroquad::math::Vec2::new(900.0, STAND_Y));
    let none = Loadout::default();
    let right = sweep(&room, there, Target::Exit(0), &none, &base());
    assert_eq!(right.found.unwrap().member.heading, Heading::Right);
    // ...and a spot back on the near platform is to the left of it.
    let home = Target::area(150.0, STAND_Y - 24.0, 100.0, 48.0);
    let left = sweep(&room, there, home, &none, &base());
    assert_eq!(left.found.unwrap().member.heading, Heading::Left);
}

#[test]
fn a_key_lack_keeps_the_abilities_and_an_ability_lack_takes_them_all() {
    let mut room = gap_room(60.0);
    room.exits[0].locked_by = Some(2);
    let everything = everything_held(&room);
    assert_eq!(everything.keys, [2]);
    assert_eq!(everything.abilities, Ability::ALL);
    let no_key = without(&everything, Lack::Key(2));
    assert!(no_key.keys.is_empty() && no_key.abilities == Ability::ALL);
    // An ability lack takes every ability: the claim is about the jump with no ability.
    let no_ability = without(&everything, Lack::Ability(Ability::Dash));
    assert!(no_ability.abilities.is_empty() && no_ability.keys == [2]);
    // The locked exit is only reached holding its key, and the sweep says so.
    let with_key = sweep(&room, Arrival::Spawn, Target::Exit(0), &everything, &base());
    assert!(with_key.found.is_some());
    let without_key = sweep(&room, Arrival::Spawn, Target::Exit(0), &no_key, &base());
    assert!(without_key.found.is_none());
}

#[test]
fn an_arrival_in_the_air_is_let_fall_and_the_run_counts_from_the_landing() {
    // A door's arrival point is often above the floor. The run limit must not end at the first
    // tick in the air, or no jump from the far end of the platform would ever be tried.
    let room = gap_room(Reach::of(&buffed()).jump_distance * 0.75);
    let high = Arrival::At(macroquad::math::Vec2::new(START_X, STAND_Y - 150.0));
    let found = sweep(&room, high, Target::Exit(0), &Loadout::default(), &base());
    assert!(
        found.found.is_some(),
        "tried {} of {}",
        found.tried,
        found.family
    );
    // The run covers the platform, not only the coyote window: far more scripts than that.
    assert!(found.natural > 5_000, "{} scripts", found.natural);
}
