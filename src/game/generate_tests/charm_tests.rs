//! Charms in a generated run (`generate_link`, `world_load::generated::findable_charms`): the
//! charm lies in a room of the dungeon, picking it up makes it owned, the run's end takes it
//! away, and a fixed seed puts it in the same room. The world is `fixture::generated_charm_world`
//! (a private copy of `tests/fixtures` with a pool of pieces, three of them with a Charm slot);
//! the fixture charms are `heart`, `swift` and `sharp` (owned at the start) and `ward` (not).
use super::super::charm_tests::Scratch;
use super::super::run_tests::game_in;
use super::fixture::generated_charm_world;
use super::{index_of, layouts, run_with_seed};
use crate::charms::CharmCatalog;
use crate::game::world_load::generated::findable_charms;
use crate::game::GameState;
use crate::room::RoomId;

/// The Long Corridor, Crossroads and Sump pieces: three Middle pieces with a Charm slot.
const CHARM_PIECES: [usize; 3] = [5, 9, 10];

fn game_with_charms(charms: (u8, u8)) -> (Scratch, GameState) {
    let scratch = generated_charm_world((0, 0), charms, &CHARM_PIECES);
    let game = game_in(&scratch);
    (scratch, game)
}

/// Every charm lying in the rooms in play, as `(room, charm id, position)`.
fn lying(game: &GameState) -> Vec<(RoomId, String, (f32, f32))> {
    let mut found = Vec::new();
    for room in &game.rooms {
        for charm in &room.charms {
            found.push((room.id, charm.charm.clone(), charm.position.into()));
        }
    }
    found
}

/// Ends the run in progress and gets back to the hub.
fn end_run(game: &mut GameState) {
    game.abandon_run();
    game.continue_after_result();
}

#[test]
fn the_findable_charms_are_those_not_owned_at_the_start_sorted_by_id() {
    let fixtures = Scratch::new();
    let catalog = CharmCatalog::load(&fixtures.0, 100.0).unwrap();
    assert_eq!(findable_charms(&catalog), ["ward"]);

    let text = |id: &str, owned: bool| {
        format!(
            "(id: \"{id}\", name: \"Charm {id}\", description: \"x\", mana_cost: 5.0, \
             effect: MaxHealth(5), color: (1, 2, 3, 255), owned_at_start: {owned})"
        )
    };
    let file = format!(
        "(charms: [{}, {}, {}, {}])",
        text("tide", false),
        text("ember", true),
        text("gale", false),
        text("moss", false)
    );
    let catalog = CharmCatalog::from_ron(&file, 100.0).unwrap();
    assert_eq!(findable_charms(&catalog), ["gale", "moss", "tide"]);

    let all_owned =
        CharmCatalog::from_ron(&format!("(charms: [{}])", text("ember", true)), 100.0).unwrap();
    assert!(findable_charms(&all_owned).is_empty());
}

#[test]
fn a_generated_run_has_the_charm_lying_in_a_room() {
    let (_scratch, mut game) = game_with_charms((1, 1));
    for seed in 0..12 {
        let plan = run_with_seed(&mut game, seed);
        let planned: Vec<_> = plan
            .rooms
            .iter()
            .flat_map(|room| room.layout.charms.iter().map(move |c| (room.instance, c)))
            .collect();
        assert_eq!(planned.len(), 1, "seed {seed}: the one charm there is");
        let (room, placed) = planned[0];
        assert_eq!(placed.charm, "ward", "seed {seed}");

        // It lies in that room in play, and in no other.
        let found = lying(&game);
        assert_eq!(
            found,
            [(room, "ward".to_owned(), placed.position)],
            "seed {seed}"
        );
        assert!(
            CHARM_PIECES
                .iter()
                .any(|piece| plan.room(room).unwrap().piece == RoomId::Custom(*piece)),
            "seed {seed}: it lies in a piece that has a Charm slot"
        );
        assert!(!game.charm_state().is_owned("ward"), "seed {seed}");
        end_run(&mut game);
    }
}

#[test]
fn picking_the_charm_up_makes_it_owned_and_takes_it_out_of_the_dungeon() {
    let (_scratch, mut game) = game_with_charms((1, 1));
    run_with_seed(&mut game, 3);
    let (room, charm, at) = lying(&game).remove(0);
    assert_eq!(charm, "ward");

    game.current = index_of(&game, room);
    game.player.place_on_floor(at.0, game.world_bounds());
    let nearby = game.room_charms();
    assert_eq!(nearby.len(), 1);
    assert!(nearby[0].in_reach, "the player stands at the charm");
    assert!(game.pick_up_charm());
    assert!(game.charm_state().is_owned("ward"));
    assert!(lying(&game).is_empty(), "no room places it any more");
    assert!(!game.pick_up_charm(), "there is nothing left to take");

    // The F5 rebuild does not put an owned charm back.
    game.reload_rooms().unwrap();
    assert!(game.charm_state().is_owned("ward"));
    assert!(lying(&game).is_empty());
}

#[test]
fn a_charm_out_of_reach_is_not_picked_up() {
    let (_scratch, mut game) = game_with_charms((1, 1));
    run_with_seed(&mut game, 3);
    let (room, _, at) = lying(&game).remove(0);
    game.current = index_of(&game, room);
    game.player
        .place_on_floor(at.0 + 400.0, game.world_bounds());
    assert!(!game.room_charms()[0].in_reach);
    assert!(!game.pick_up_charm());
    assert!(!game.charm_state().is_owned("ward"));
    assert_eq!(lying(&game).len(), 1);
}

#[test]
fn the_runs_end_takes_the_charm_away_and_the_next_dungeon_has_one_again() {
    let (_scratch, mut game) = game_with_charms((1, 1));
    run_with_seed(&mut game, 4);
    let (room, _, at) = lying(&game).remove(0);
    game.current = index_of(&game, room);
    game.player.place_on_floor(at.0, game.world_bounds());
    assert!(game.pick_up_charm());
    assert!(game.charm_state().is_owned("ward"));

    end_run(&mut game);
    assert!(!game.charm_state().is_owned("ward"), "gone with the run");

    run_with_seed(&mut game, 5);
    assert!(!game.charm_state().is_owned("ward"));
    assert_eq!(lying(&game).len(), 1, "the next dungeon has another");
}

#[test]
fn the_same_fixed_seed_puts_the_charm_in_the_same_room_and_place() {
    let (_scratch, mut game) = game_with_charms((1, 1));
    let mut rooms = std::collections::HashSet::new();
    for seed in 0..12 {
        run_with_seed(&mut game, seed);
        let first = lying(&game);
        let rebuilt = layouts(&game);
        end_run(&mut game);
        run_with_seed(&mut game, seed);
        assert_eq!(lying(&game), first, "seed {seed}");
        assert_eq!(layouts(&game), rebuilt, "seed {seed}");
        rooms.insert(first[0].0);
        end_run(&mut game);
    }
    assert!(rooms.len() > 1, "other seeds put it elsewhere: {rooms:?}");
}

#[test]
fn zero_charms_in_the_rules_lays_none_whatever_slots_the_pieces_have() {
    let (_scratch, mut game) = game_with_charms((0, 0));
    for seed in 0..8 {
        run_with_seed(&mut game, seed);
        assert!(lying(&game).is_empty(), "seed {seed}");
        end_run(&mut game);
    }
}

#[test]
fn only_charms_the_player_does_not_start_with_are_ever_lying() {
    // Two to three wanted, one findable: the one is laid, and heart, swift and sharp never.
    let (_scratch, mut game) = game_with_charms((2, 3));
    for seed in 0..12 {
        run_with_seed(&mut game, seed);
        let ids: Vec<_> = lying(&game).into_iter().map(|(_, id, _)| id).collect();
        assert_eq!(ids, ["ward"], "seed {seed}");
        end_run(&mut game);
    }
}

#[test]
fn a_pool_without_charm_slots_cannot_meet_a_minimum_and_the_run_says_so() {
    let scratch = generated_charm_world((0, 0), (1, 1), &[]);
    let mut game = game_in(&scratch);
    game.set_fixed_seed(Some(1));
    game.update(super::walk(1.0), 10.0);
    assert!(!game.run_in_progress(), "the run does not start");
    let why = game.start_failure().expect("the hub says why");
    assert!(
        why.contains("charms.min is 1 but only 0 Charm slots exist"),
        "{why}"
    );
}
