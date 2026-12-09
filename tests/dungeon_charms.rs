//! Charms in a generated dungeon (`docs/dungeon-gen.md`): `generate_with_charms` lays charms in
//! the Charm slots of the rooms it joins. Built from the fixture pool and `pieces::charm_pool`,
//! never from `assets/`: the count stays within the range, the slots and the charms there are, no
//! charm lies twice, each lies at its slot, the same seed gives the same plan, and a plan with no
//! charms to give is the plan `generate` makes.
mod support;

use hollow_steps::dungeon_gen::{
    generate, generate_with_charms, DungeonPlan, GenError, PlannedRoom,
};
use hollow_steps::editor::RoomLayout;
use hollow_steps::mirror::mirror_layout;
use hollow_steps::piece::{PickupSlot, SlotKind};
use hollow_steps::room::RoomId;
use hollow_steps::room_charms::CharmPlacement;
use hollow_steps::variety::generator::CountRange;
use hollow_steps::variety::GeneratorRules;
use std::collections::HashSet;
use support::pieces::{self, BOSS_A, BOSS_B, CHARM_ROOMS, START_A, START_B};
use support::plan_rules::assert_plan_valid;

type Pool = Vec<(RoomId, RoomLayout)>;

fn rules(min: i32, max: i32) -> GeneratorRules {
    GeneratorRules {
        charms: CountRange { min, max },
        ..pieces::rules()
    }
}

fn plan_with(
    pool: &Pool,
    rules: &GeneratorRules,
    ids: &[String],
    seed: u64,
) -> Result<DungeonPlan, GenError> {
    generate_with_charms(pool, &pieces::hub(), &pieces::config(), rules, ids, seed)
}

fn plan(pool: &Pool, rules: &GeneratorRules, ids: &[String], seed: u64) -> DungeonPlan {
    plan_with(pool, rules, ids, seed).unwrap_or_else(|error| panic!("seed {seed}: {error}"))
}

fn without(pool: Pool, ids: &[RoomId]) -> Pool {
    pool.into_iter()
        .filter(|(id, _)| !ids.contains(id))
        .collect()
}

/// The piece `room` was made from, as the plan placed it (mirrored or not).
fn source_of(pool: &Pool, room: &PlannedRoom) -> RoomLayout {
    let authored = &pool.iter().find(|(id, _)| *id == room.piece).unwrap().1;
    if room.mirrored {
        mirror_layout(authored)
    } else {
        authored.clone()
    }
}

/// Where the piece of `room` has its Charm slots, as the plan placed it.
fn charm_slots(pool: &Pool, room: &PlannedRoom) -> Vec<(f32, f32)> {
    let source = source_of(pool, room);
    let slots = source.slots.iter();
    slots
        .filter(|slot| slot.kind == SlotKind::Charm)
        .map(|slot| slot.position)
        .collect()
}

/// Every charm the plan lays, with the room (instance id) it lies in.
fn lying(plan: &DungeonPlan) -> Vec<(RoomId, &CharmPlacement)> {
    let mut found = Vec::new();
    for room in &plan.rooms {
        found.extend(
            room.layout
                .charms
                .iter()
                .map(|charm| (room.instance, charm)),
        );
    }
    found
}

fn with_slot_in(mut pool: Pool, id: RoomId) -> Pool {
    let room = pool.iter_mut().find(|(known, _)| *known == id).unwrap();
    room.1
        .slots
        .push(PickupSlot::new((180.0, 440.0), SlotKind::Charm));
    pool
}

// ---- what a plan holds ----

#[test]
fn the_count_stays_within_the_range_the_slots_and_the_charms_there_are() {
    let pool = pieces::charm_pool();
    // (min, max, how many charms to give); the range is cut down to the charms there are.
    for (min, max, given) in [
        (0, 3, 5),
        (1, 3, 5),
        (2, 2, 5),
        (0, 8, 2),
        (1, 4, 1),
        (3, 3, 2),
    ] {
        let rules = rules(min, max);
        let ids = pieces::charm_ids(given);
        let mut counts = HashSet::new();
        for seed in 0..120 {
            let plan = plan(&pool, &rules, &ids, seed);
            let count = lying(&plan).len();
            let slots: usize = plan.rooms.iter().map(|r| charm_slots(&pool, r).len()).sum();
            let top = (max as usize).min(slots).min(given);
            let low = (min as usize).min(given);
            assert!(
                (low..=top).contains(&count),
                "range {min}..{max}, {given} ids, seed {seed}: {count} charms, {slots} slots"
            );
            counts.insert(count);
            assert_plan_valid(&plan, &pool, &pieces::hub(), &pieces::config(), &rules);
        }
        // Unless the range is cut down to one number, the count is not always the same.
        let fixed = min.min(given as i32) == max.min(given as i32);
        assert!(
            counts.len() > 1 || fixed,
            "range {min}..{max}, {given} ids: always {counts:?}"
        );
    }
}

#[test]
fn no_charm_lies_twice_and_every_charm_is_one_that_was_given() {
    let pool = pieces::charm_pool();
    let ids = pieces::charm_ids(5);
    for seed in 0..200 {
        let plan = plan(&pool, &rules(1, 4), &ids, seed);
        let found = lying(&plan);
        let distinct: HashSet<_> = found
            .iter()
            .map(|(_, charm)| charm.charm.as_str())
            .collect();
        assert_eq!(distinct.len(), found.len(), "seed {seed}: a charm twice");
        assert!(
            distinct
                .iter()
                .all(|id| ids.iter().any(|given| given == id)),
            "seed {seed}: {distinct:?}"
        );
    }
}

#[test]
fn each_charm_lies_at_a_charm_slot_of_its_room_and_no_slot_holds_two() {
    let pool = pieces::charm_pool();
    let ids = pieces::charm_ids(6);
    let hub = pieces::hub();
    for seed in 0..200 {
        let plan = plan(&pool, &rules(1, 4), &ids, seed);
        for room in &plan.rooms {
            let mut free = charm_slots(&pool, room);
            for charm in &room.layout.charms {
                let at = free
                    .iter()
                    .position(|slot| *slot == charm.position)
                    .unwrap_or_else(|| {
                        panic!("seed {seed}: {:?} lies off its slot", room.instance)
                    });
                free.remove(at);
            }
            room.layout
                .validate_geometry()
                .unwrap_or_else(|error| panic!("seed {seed}: {:?}: {error}", room.instance));
            assert!(room.layout.slots.is_empty(), "seed {seed}: slots kept");
        }
        assert!(
            plan.hub.charms.is_empty(),
            "seed {seed}: a charm in the hub"
        );
        assert_eq!(plan.hub.items, hub.1.items);
    }
}

#[test]
fn a_charm_may_lie_in_a_start_room_and_in_a_boss_room() {
    let config = pieces::config();
    // The only Charm slot of the pool is in the only Start piece, then in the only Boss piece.
    for (piece, room) in [
        (START_A, config.start_room),
        (BOSS_A, config.final_boss_room),
    ] {
        let pool = with_slot_in(without(pieces::pool(), &[START_B, BOSS_B]), piece);
        for seed in 0..60 {
            let plan = plan(&pool, &rules(1, 1), &pieces::charm_ids(3), seed);
            let found = lying(&plan);
            assert_eq!(found.len(), 1, "{piece:?}, seed {seed}");
            assert_eq!(found[0].0, room, "{piece:?}, seed {seed}");
        }
    }
}

#[test]
fn a_charm_the_piece_already_holds_is_not_given_again() {
    let mut pool = pieces::charm_pool();
    pool.iter_mut()
        .find(|(id, _)| *id == CHARM_ROOMS[1])
        .unwrap()
        .1
        .charms
        .push(CharmPlacement {
            charm: "ember".to_owned(),
            position: (600.0, 440.0),
        });
    let ids = pieces::charm_ids(3);
    for seed in 0..200 {
        let plan = plan(&pool, &rules(0, 3), &ids, seed);
        let embers = lying(&plan)
            .iter()
            .filter(|(_, charm)| charm.charm == "ember")
            .count();
        assert!(embers <= 1, "seed {seed}: {embers} embers");
    }
}

// ---- the draw ----

#[test]
fn the_same_seed_gives_the_same_plan_whatever_order_the_pieces_and_charms_come_in() {
    let pool = pieces::charm_pool();
    let ids = pieces::charm_ids(5);
    let mut reversed_pool = pool.clone();
    reversed_pool.reverse();
    let mut reversed_ids = ids.clone();
    reversed_ids.reverse();
    let mut twice = ids.clone();
    twice.extend(ids.clone());
    for seed in [0, 1, 7, 42, 1999] {
        let first = plan(&pool, &rules(1, 3), &ids, seed);
        assert_eq!(first, plan(&pool, &rules(1, 3), &ids, seed), "seed {seed}");
        assert_eq!(
            first,
            plan(&reversed_pool, &rules(1, 3), &ids, seed),
            "seed {seed}"
        );
        assert_eq!(
            first,
            plan(&pool, &rules(1, 3), &reversed_ids, seed),
            "seed {seed}"
        );
        assert_eq!(
            first,
            plan(&pool, &rules(1, 3), &twice, seed),
            "seed {seed}: an id given twice is one id"
        );
    }
}

#[test]
fn seeds_vary_how_many_charms_which_and_where() {
    let pool = pieces::charm_pool();
    let ids = pieces::charm_ids(5);
    let plans: Vec<_> = (0..200)
        .map(|s| plan(&pool, &rules(1, 2), &ids, s))
        .collect();
    let counts: HashSet<_> = plans.iter().map(|p| lying(p).len()).collect();
    assert_eq!(counts, HashSet::from([1, 2]), "both counts of 1..2 turn up");
    let which: HashSet<_> = plans
        .iter()
        .flat_map(|p| lying(p).into_iter().map(|(_, c)| c.charm.clone()))
        .collect();
    assert!(which.len() >= 4, "{which:?}");
    let rooms: HashSet<_> = plans
        .iter()
        .flat_map(|p| lying(p).into_iter().map(|(room, _)| format!("{room:?}")))
        .collect();
    assert!(rooms.len() >= 3, "{rooms:?}");
}

/// The charm pool with one Charm slot in all, in a corridor most dungeons do not use, and a
/// generous number of attempts: a dungeon without that piece is drawn again.
fn one_charm_slot() -> (Pool, GeneratorRules) {
    let pool = without(pieces::charm_pool(), &[CHARM_ROOMS[0], CHARM_ROOMS[2]]);
    let rules = GeneratorRules {
        attempts: 1000,
        ..rules(1, 1)
    };
    (pool, rules)
}

#[test]
fn a_dungeon_that_cannot_hold_the_minimum_is_drawn_again_until_it_does() {
    let (pool, rules) = one_charm_slot();
    let ids = pieces::charm_ids(2);
    let mut retried = false;
    for seed in 0..150 {
        let plan = plan(&pool, &rules, &ids, seed);
        assert_eq!(lying(&plan).len(), 1, "seed {seed}");
        assert!(
            plan.rooms.iter().any(|room| room.piece == CHARM_ROOMS[1]),
            "seed {seed}: the piece with the slot is in the dungeon"
        );
        retried |= plan.attempts > 1;
    }
    assert!(retried, "some seed needed more than one attempt");
    // With no minimum, a dungeon without that piece has no charm.
    let free = GeneratorRules {
        charms: CountRange { min: 0, max: 1 },
        ..rules
    };
    let none = (0..150)
        .map(|s| plan(&pool, &free, &ids, s))
        .filter(|plan| lying(plan).is_empty())
        .count();
    assert!(none > 0, "without a minimum some dungeons hold no charm");
}

#[test]
fn when_an_attempt_lacks_the_slot_the_error_says_so() {
    let (pool, rules) = one_charm_slot();
    let rules = GeneratorRules {
        attempts: 1,
        ..rules
    };
    let texts: Vec<_> = (0..80)
        .filter_map(|seed| plan_with(&pool, &rules, &pieces::charm_ids(2), seed).err())
        .map(|error| error.to_string())
        .collect();
    assert!(!texts.is_empty(), "one attempt is not always enough");
    let charm = "charms.min is 1 but the rooms joined hold only 0 Charm slots";
    assert!(
        texts.iter().any(|text| text.contains(charm)),
        "no error says so: {texts:?}"
    );
}

#[test]
fn every_seed_of_a_charm_pool_builds_within_the_attempts() {
    let pool = pieces::charm_pool();
    let ids = pieces::charm_ids(5);
    let rules = rules(1, 2);
    let mut attempts = 0u64;
    for seed in 0..500 {
        let plan = plan(&pool, &rules, &ids, seed);
        assert!(plan.attempts <= rules.attempts as u32, "seed {seed}");
        assert_plan_valid(&plan, &pool, &pieces::hub(), &pieces::config(), &rules);
        attempts += u64::from(plan.attempts);
    }
    let mean = attempts as f64 / 500.0;
    eprintln!("mean attempts over 500 charm seeds: {mean:.3}");
    assert!(mean < 4.0, "mean attempts {mean}");
}

// ---- no charms to give, or none asked for ----

#[test]
fn with_no_ids_generate_and_generate_with_charms_make_the_same_plan() {
    let (hub, config) = (pieces::hub(), pieces::config());
    for pool in [pieces::pool(), pieces::charm_pool()] {
        // Rules that ask for charms count as 0 to 0 when there are none to give.
        for rules in [pieces::rules(), rules(1, 2), rules(2, 3)] {
            for seed in 0..60 {
                let plain = generate(&pool, &hub, &config, &rules, seed).unwrap();
                let with = plan(&pool, &rules, &[], seed);
                assert_eq!(plain, with, "seed {seed}");
                assert!(lying(&with).is_empty(), "seed {seed}");
            }
        }
    }
}

#[test]
fn charms_zero_to_zero_never_places_one_and_changes_nothing_else() {
    let pool = pieces::charm_pool();
    let (hub, config) = (pieces::hub(), pieces::config());
    let ids = pieces::charm_ids(8);
    for seed in 0..100 {
        let plain = generate(&pool, &hub, &config, &pieces::rules(), seed).unwrap();
        let with = plan(&pool, &pieces::rules(), &ids, seed);
        assert_eq!(plain, with, "seed {seed}");
        assert!(lying(&with).is_empty(), "seed {seed}");
    }
}

#[test]
fn asking_for_charms_does_not_change_the_rooms_keys_or_locks_of_the_dungeon() {
    // A new stream draws the charms, so the rest of the plan is the plan it would have been
    // when the same rooms are joined.
    let pool = pieces::pool();
    let (hub, config) = (pieces::hub(), pieces::config());
    let ids = pieces::charm_ids(4);
    for seed in 0..100 {
        let plain = generate(&pool, &hub, &config, &pieces::rules(), seed).unwrap();
        let asked = plan(&pool, &rules(0, 3), &ids, seed);
        assert_eq!(
            plain, asked,
            "seed {seed}: no Charm slot, so nothing differs"
        );
    }
}

// ---- errors ----

#[test]
fn a_minimum_above_the_charm_slots_there_are_says_so() {
    let (pool, _) = one_charm_slot();
    let error = plan_with(&pool, &rules(2, 3), &pieces::charm_ids(5), 1).unwrap_err();
    assert!(
        matches!(error, GenError::NotEnoughCharmSlots { need: 2, have: 1 }),
        "{error:?}"
    );
    assert_eq!(
        error.to_string(),
        "charms.min is 2 but only 1 Charm slot exists"
    );

    let none = pieces::pool();
    let error = plan_with(&none, &rules(1, 1), &pieces::charm_ids(5), 1).unwrap_err();
    assert_eq!(
        error.to_string(),
        "charms.min is 1 but only 0 Charm slots exist"
    );
}

#[test]
fn the_minimum_is_cut_down_to_the_charms_there_are_not_refused() {
    let (pool, rules) = one_charm_slot();
    // Two wanted, one slot, but only one charm to give: the one slot is enough.
    let rules = GeneratorRules {
        charms: CountRange { min: 2, max: 3 },
        ..rules
    };
    for seed in 0..40 {
        let plan = plan(&pool, &rules, &pieces::charm_ids(1), seed);
        assert_eq!(lying(&plan).len(), 1, "seed {seed}");
    }
}

#[test]
fn bad_charm_rules_are_refused_naming_the_field() {
    for (rules, field) in [
        (rules(-1, 2), "generator.charms.min"),
        (rules(0, 9), "generator.charms.max"),
        (rules(3, 2), "generator.charms.min"),
    ] {
        let error = plan_with(&pieces::charm_pool(), &rules, &pieces::charm_ids(2), 1).unwrap_err();
        assert!(error.to_string().contains(field), "{error}");
    }
}
