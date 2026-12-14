//! Loops in a generated run (`generator.loops`): the extra link is there in the world, can be
//! walked both ways, and the map screen draws it. The world is `fixture::generated_world` with a
//! loop asked for. The player is moved through exits.
use super::super::charm_tests::Scratch;
use super::super::run_tests::game_in;
use super::fixture::generated_world;
use super::{route, run_with_seed};
use crate::game::GameState;
use crate::room::{Exit, RoomId};

fn game_with_loops() -> (Scratch, GameState) {
    let scratch = generated_world((0, 0));
    let rules = std::fs::read_to_string(scratch.0.join("variety.ron")).unwrap();
    assert!(rules.contains("attempts: 200"), "{rules}");
    let rules = rules.replace("attempts: 200", "loops: (min: 1, max: 2), attempts: 2000");
    scratch.write("variety.ron", &rules);
    let game = game_in(&scratch);
    (scratch, game)
}

fn exit_to(game: &GameState, to: RoomId) -> Exit {
    let exits = &game.rooms[game.current].exits;
    *exits
        .iter()
        .find(|exit| exit.target_room == to)
        .unwrap_or_else(|| panic!("no exit to {to:?}"))
}

fn walk_to(game: &mut GameState, to: RoomId) {
    let here = game.room().id;
    if here == to {
        return;
    }
    let way = route(game, here, to).expect("a way there");
    for next in way.into_iter().skip(1) {
        game.use_exit(exit_to(game, next));
        assert_eq!(game.room().id, next);
    }
}

#[test]
fn a_loop_in_a_run_can_be_walked_both_ways_and_is_on_the_map() {
    let (_scratch, mut game) = game_with_loops();
    for seed in 0..10 {
        let plan = run_with_seed(&mut game, seed);
        assert!(!plan.loops.is_empty(), "seed {seed}");
        for &(a, b) in &plan.loops {
            walk_to(&mut game, a);
            game.use_exit(exit_to(&game, b));
            assert_eq!(game.room().id, b, "seed {seed}: through the loop");
            game.update(Default::default(), 0.0);
            game.use_exit(exit_to(&game, a));
            assert_eq!(game.room().id, a, "seed {seed}: and back");
            game.update(Default::default(), 0.0);

            let map = game.play_map();
            for (from, to) in [(a, b), (b, a)] {
                let link = map.links.iter().find(|l| l.from == from && l.to == to);
                let link = link.unwrap_or_else(|| panic!("seed {seed}: not on the map"));
                assert!(!link.one_way, "seed {seed}");
            }
        }
        game.abandon_run();
        game.continue_after_result();
    }
}
