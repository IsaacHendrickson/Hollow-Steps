//! Locks on side branches in a generated run (`generator.side_lock_percent`): the door into the
//! branch refuses without its key, opens with it, and the branch holds a reward; the map screen
//! numbers it. The world is `fixture::generated_charm_world` with every drawn lock trying for a
//! side branch. The player is moved through exits and put beside what is picked up.
use super::super::charm_tests::Scratch;
use super::super::run_tests::{game_in, HUB};
use super::fixture::generated_charm_world;
use super::{index_of, route, run_with_seed};
use crate::game::GameState;
use crate::item::Item;
use crate::room::{Exit, RoomId};

/// The Long Corridor and the three dead ends that have Key slots.
const CHARM_PIECES: [usize; 4] = [5, 12, 13, 14];

fn game_with_side_locks(keys: (u8, u8)) -> (Scratch, GameState) {
    let scratch = generated_charm_world(keys, (1, 1), &CHARM_PIECES);
    let rules = std::fs::read_to_string(scratch.0.join("variety.ron")).unwrap();
    assert!(rules.contains("attempts: 200"), "{rules}");
    let rules = rules.replace("attempts: 200", "side_lock_percent: 100.0, attempts: 200");
    scratch.write("variety.ron", &rules);
    let game = game_in(&scratch);
    (scratch, game)
}

fn end_run(game: &mut GameState) {
    game.abandon_run();
    game.continue_after_result();
}

/// A locked exit that leads away from the way to the boss, and the room it is in.
fn side_door(game: &GameState) -> Option<(RoomId, Exit)> {
    let to_boss = route(game, RoomId::First, RoomId::Boss)?;
    game.rooms.iter().find_map(|room| {
        let exit = room.exits.iter().find(|exit| {
            exit.locked_by.is_some() && !to_boss.contains(&exit.target_room) && room.id != HUB
        })?;
        // The way back out of a branch is never the locked side.
        Some((room.id, *exit))
    })
}

/// The rooms the player can walk to from where he stands without meeting a lock, each with the
/// rooms to enter on the way there.
fn open_rooms(game: &GameState) -> Vec<(RoomId, Vec<RoomId>)> {
    let mut found = vec![(game.room().id, Vec::new())];
    let mut next = 0;
    while next < found.len() {
        let (here, way) = found[next].clone();
        next += 1;
        for exit in &game.rooms[index_of(game, here)].exits {
            let to = exit.target_room;
            if exit.locked_by.is_none() && to != HUB && !found.iter().any(|(id, _)| *id == to) {
                let mut longer = way.clone();
                longer.push(to);
                found.push((to, longer));
            }
        }
    }
    found
}

/// Walks to `room` through open exits, one after another.
fn walk_to(game: &mut GameState, room: RoomId) {
    let (_, way) = open_rooms(game)
        .into_iter()
        .find(|(id, _)| *id == room)
        .unwrap_or_else(|| panic!("no open way to {room:?}"));
    for next in way {
        let exit = *game
            .room()
            .exits
            .iter()
            .find(|exit| exit.target_room == next && exit.locked_by.is_none())
            .unwrap();
        game.use_exit(exit);
        assert_eq!(game.room().id, next);
    }
}

/// Puts the player beside every key and charm of the current room and takes it.
fn take_everything_here(game: &mut GameState) {
    let items: Vec<f32> = game.rooms[game.current]
        .items
        .iter()
        .map(|item| item.position.x)
        .collect();
    for x in items {
        game.player.place_on_floor(x, game.world_bounds());
        assert!(game.pick_up_item(), "the item is within reach");
    }
    let charms: Vec<f32> = game.rooms[game.current]
        .charms
        .iter()
        .map(|charm| charm.position.x)
        .collect();
    for x in charms {
        game.player.place_on_floor(x, game.world_bounds());
        assert!(game.pick_up_charm(), "the charm is within reach");
    }
}

/// The first seed with a side door that has the charm behind it.
fn seed_with_a_charm_behind_a_side_door(game: &mut GameState) -> u64 {
    (0..100)
        .find(|&seed| {
            run_with_seed(game, seed);
            let behind = side_door(game).is_some() && {
                let open = open_rooms(game);
                game.rooms.iter().any(|room| {
                    !room.charms.is_empty() && !open.iter().any(|(id, _)| *id == room.id)
                })
            };
            end_run(game);
            behind
        })
        .expect("a side door with a charm behind it in 100 seeds")
}

#[test]
fn a_side_door_refuses_without_its_key_opens_with_it_and_leads_to_a_charm() {
    let (_scratch, mut game) = game_with_side_locks((1, 1));
    let seed = seed_with_a_charm_behind_a_side_door(&mut game);
    run_with_seed(&mut game, seed);
    let (at, door) = side_door(&game).unwrap();
    assert_eq!(door.locked_by, Some(1));
    let charm_room = game.rooms.iter().find(|room| !room.charms.is_empty());
    let charm_room = charm_room.unwrap().id;
    let key_room = game.rooms.iter().find(|room| {
        let items = room.items.iter();
        items.into_iter().any(|item| item.item == Item::Key(1))
    });
    let key_room = key_room.unwrap().id;

    walk_to(&mut game, at);
    game.use_exit(door);
    assert_eq!(game.room().id, at, "the door refuses");
    assert_eq!(game.notice(), Some("Locked: needs Key 1"));
    assert!(!open_rooms(&game).iter().any(|(id, _)| *id == charm_room));

    walk_to(&mut game, key_room);
    take_everything_here(&mut game);
    assert!(game.player.collected_items().contains(&Item::Key(1)));

    walk_to(&mut game, at);
    game.use_exit(door);
    assert_eq!(game.room().id, door.target_room, "the door opens");
    assert!(!game.player.collected_items().contains(&Item::Key(1)));

    walk_to(&mut game, charm_room);
    take_everything_here(&mut game);
    assert!(game.charm_state().is_owned("ward"), "the reward");
    walk_to(&mut game, at);
}

#[test]
fn the_map_screen_numbers_a_side_door_until_it_is_opened() {
    let (_scratch, mut game) = game_with_side_locks((1, 1));
    let seed = seed_with_a_charm_behind_a_side_door(&mut game);
    run_with_seed(&mut game, seed);
    let (at, door) = side_door(&game).unwrap();
    let lock = |game: &GameState, from, to| {
        let map = game.play_map();
        let link = map.links.iter().find(|l| l.from == from && l.to == to);
        link.expect("the exit is on the map").lock
    };

    walk_to(&mut game, at);
    game.update(Default::default(), 0.0);
    assert_eq!(lock(&game, at, door.target_room), Some(1));

    game.player.collect_item(Item::Key(1));
    game.use_exit(door);
    game.update(Default::default(), 0.0);
    assert_eq!(lock(&game, at, door.target_room), None, "opened");
    assert_eq!(lock(&game, door.target_room, at), None, "the way back");
}

#[test]
fn runs_with_side_locks_can_be_played_to_the_boss_room_and_every_charm() {
    let (_scratch, mut game) = game_with_side_locks((2, 2));
    let mut side_doors = 0;
    for seed in 0..25 {
        run_with_seed(&mut game, seed);
        side_doors += usize::from(side_door(&game).is_some());
        // Take everything that can be walked to, open a door there is a key for, and repeat.
        let mut seen = Vec::new();
        loop {
            for (room, _) in open_rooms(&game) {
                walk_to(&mut game, room);
                take_everything_here(&mut game);
                seen.push(room);
            }
            let held = game.player.collected_items().to_vec();
            let next = open_rooms(&game).into_iter().find_map(|(room, _)| {
                let exit = game.rooms[index_of(&game, room)]
                    .exits
                    .iter()
                    .find(|exit| {
                        exit.locked_by
                            .is_some_and(|key| held.contains(&Item::Key(key)))
                    })?;
                Some((room, *exit))
            });
            let Some((room, exit)) = next else {
                break;
            };
            walk_to(&mut game, room);
            game.use_exit(exit);
            assert_eq!(game.room().id, exit.target_room, "seed {seed}");
        }
        assert!(seen.contains(&RoomId::Boss), "seed {seed}: no boss room");
        assert!(
            game.rooms.iter().all(|room| room.charms.is_empty()),
            "seed {seed}: a charm out of reach"
        );
        end_run(&mut game);
    }
    assert!(side_doors > 0, "no seed had a side door");
}
