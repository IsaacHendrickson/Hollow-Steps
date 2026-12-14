//! The dungeon checker with the Wall Jump as the ability a gate needs: the same rules as the Dash
//! and the Double Jump, told apart from both, and the three together.
use super::*;

/// A gate on the way in from First (its exit at 100 on the right edge) to `to` in Second.
fn gate_needing(to: &ExitPlacement, needs: &[Ability]) -> Gate {
    Gate {
        needs: needs.to_vec(),
        ..gate_from(FIRST, 100.0, to)
    }
}

/// First (with a key and `pickups`), Second (a door locked by that key to the boss, gated by
/// `needs` on the way in from First, and an exit back) and the boss.
fn dungeon_gated_by(needs: &[Ability], pickups: &[Item]) -> Vec<(RoomId, RoomLayout)> {
    let to_boss = locked(200.0, BOSS, 1);
    let mut second = room(SECOND, vec![exit(100.0, FIRST), to_boss.clone()], &[]);
    second.1.gates = vec![gate_needing(&to_boss, needs)];
    let mut items = vec![Item::Key(1)];
    items.extend_from_slice(pickups);
    dungeon(vec![
        room(FIRST, vec![exit(100.0, SECOND), exit(300.0, HUB)], &items),
        second,
        room(BOSS, vec![exit(100.0, SECOND)], &[]),
    ])
}

fn unobtainable(needs: &[Ability]) -> Problem {
    Problem::AbilityUnobtainable {
        room: "Second".into(),
        exit: "right edge exit at 200".into(),
        needs: needs.to_vec(),
    }
}

#[test]
fn the_wall_jump_has_a_bit_of_its_own_that_reads_back() {
    let bit = ability_bit(Ability::WallJump);
    assert_ne!(bit, 0);
    for other in [Ability::Dash, Ability::DoubleJump] {
        assert_eq!(ability_bit(other) & bit, 0, "{}", other.name());
    }
    assert_eq!(abilities_of(bit), [Ability::WallJump]);
}

#[test]
fn a_gate_that_needs_the_wall_jump_passes_when_the_pickup_lies_before_it() {
    let rooms = dungeon_gated_by(&[Ability::WallJump], &[Item::WallJump]);
    assert_eq!(problems(&rooms), []);
    assert_eq!(check(&rooms, &plain_config()), [], "without a hub too");
}

#[test]
fn taking_the_wall_jump_pickup_away_reports_the_gate_by_the_abilitys_name() {
    let mut rooms = dungeon_gated_by(&[Ability::WallJump], &[Item::WallJump]);
    assert_eq!(problems(&rooms), []);

    rooms[1]
        .1
        .items
        .retain(|placed| placed.item != Item::WallJump);

    let found = problems(&rooms);
    assert!(
        found.contains(&unobtainable(&[Ability::WallJump])),
        "{found:?}"
    );
    assert!(
        texts(&found).contains(
            &"Second: the right edge exit at 200 needs Wall Jump, \
              which cannot be picked up before it"
                .to_owned()
        ),
        "{:?}",
        texts(&found)
    );
}

#[test]
fn a_wall_jump_that_lies_behind_its_own_gate_is_reported() {
    let to_second = exit(100.0, SECOND);
    let mut first = room(FIRST, vec![to_second.clone(), exit(300.0, BOSS)], &[]);
    first.1.gates = vec![Gate {
        from: Entrance::Arrival {
            room: HUB,
            exit: ExitRef::Edge {
                edge: RoomEdge::Right,
                offset: 100.0,
            },
        },
        exit: ExitRef::of(&to_second),
        needs: vec![Ability::WallJump],
    }];
    let rooms = dungeon(vec![
        first,
        room(SECOND, vec![exit(100.0, FIRST)], &[Item::WallJump]),
        room(BOSS, vec![exit(100.0, HUB)], &[]),
    ]);
    assert_eq!(
        problems(&rooms),
        [
            Problem::Unreachable {
                room: "Second".into()
            },
            Problem::AbilityUnobtainable {
                room: "First".into(),
                exit: "right edge exit at 100".into(),
                needs: vec![Ability::WallJump],
            },
        ]
    );
}

#[test]
fn no_other_ability_opens_a_wall_jump_gate_and_the_wall_jump_opens_no_other() {
    for other in [Item::Dash, Item::DoubleJump] {
        let rooms = dungeon_gated_by(&[Ability::WallJump], &[other]);
        assert!(problems(&rooms).contains(&unobtainable(&[Ability::WallJump])));
    }
    for other in [Ability::Dash, Ability::DoubleJump] {
        let rooms = dungeon_gated_by(&[other], &[Item::WallJump]);
        assert!(problems(&rooms).contains(&unobtainable(&[other])));
    }
}

#[test]
fn a_gate_that_needs_all_three_reports_only_what_is_missing_and_passes_with_all() {
    let all = [Ability::Dash, Ability::DoubleJump, Ability::WallJump];
    let two = problems(&dungeon_gated_by(&all, &[Item::Dash, Item::DoubleJump]));
    assert!(two.contains(&unobtainable(&[Ability::WallJump])), "{two:?}");

    assert_eq!(
        problems(&dungeon_gated_by(
            &all,
            &[Item::Dash, Item::DoubleJump, Item::WallJump]
        )),
        []
    );
}

/// First, with a free way to the boss, a free way into Second and one into Spare; Second's only
/// exit needs the Wall Jump from the arrival from First.
fn pit(first: &[Item], second_items: &[Item], spare: &[Item]) -> Vec<(RoomId, RoomLayout)> {
    let way_out = exit(100.0, FIRST);
    let mut second = room(SECOND, vec![way_out.clone()], second_items);
    second.1.gates = vec![gate_needing(&way_out, &[Ability::WallJump])];
    dungeon(vec![
        room(
            FIRST,
            vec![exit(100.0, SECOND), exit(300.0, SPARE), exit(500.0, BOSS)],
            first,
        ),
        second,
        room(BOSS, vec![exit(100.0, FIRST)], &[]),
        room(SPARE, vec![exit(100.0, FIRST)], spare),
    ])
}

#[test]
fn arriving_in_a_shaft_before_the_wall_jump_is_a_trap() {
    let rooms = pit(&[], &[], &[Item::WallJump]);
    assert_eq!(
        problems(&rooms),
        [Problem::Trap {
            room: "Second".into(),
            entrance: "the arrival from First (right edge exit at 100)".into(),
            holding: Vec::new(),
        }]
    );
}

#[test]
fn a_shaft_the_wall_jump_lies_in_is_no_trap() {
    assert_eq!(problems(&pit(&[], &[Item::WallJump], &[])), []);
}
