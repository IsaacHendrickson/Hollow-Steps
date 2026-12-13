//! Locks on side branches (`generator.side_lock_percent`, `docs/dungeon-gen.md`) on the fixture
//! pool: at 0 nothing changes, above it some locks move into branches that hold something, and
//! every plan still follows the rules and passes the checker.
mod support;

use hollow_steps::dungeon_gen::{generate_with_charms, DungeonPlan};
use hollow_steps::editor::RoomLayout;
use hollow_steps::item::Item;
use hollow_steps::room::RoomId;
use hollow_steps::seed::fnv1a;
use hollow_steps::variety::generator::CountRange;
use hollow_steps::variety::GeneratorRules;
use support::pieces;
use support::plan_rules::assert_plan_valid;

/// A pool, the rules it is built with and the charms it may hand out.
struct Case {
    name: &'static str,
    pool: Vec<(RoomId, RoomLayout)>,
    rules: GeneratorRules,
    charms: Vec<String>,
}

impl Case {
    /// The fixture pool: no Charm slot, so only a key can be worth a side lock.
    fn keys_only() -> Self {
        Self {
            name: "keys only",
            pool: pieces::pool(),
            rules: pieces::rules(),
            charms: Vec::new(),
        }
    }

    /// The fixture pool with its Charm rooms, one or two charms a run.
    fn charms() -> Self {
        Self {
            name: "charms",
            pool: pieces::charm_pool(),
            rules: GeneratorRules {
                charms: CountRange { min: 1, max: 2 },
                ..pieces::rules()
            },
            charms: pieces::charm_ids(4),
        }
    }

    fn at(mut self, percent: f32) -> Self {
        self.rules.side_lock_percent = percent;
        self
    }

    fn plan(&self, seed: u64) -> DungeonPlan {
        generate_with_charms(
            &self.pool,
            &pieces::hub(),
            &pieces::config(),
            &self.rules,
            &self.charms,
            seed,
        )
        .unwrap_or_else(|error| panic!("{}, seed {seed}: {error}", self.name))
    }

    /// The rooms behind the side locks of a plan that passes every rule.
    fn side_doors(&self, plan: &DungeonPlan) -> Vec<RoomId> {
        let (hub, config) = (pieces::hub(), pieces::config());
        assert_plan_valid(plan, &self.pool, &hub, &config, &self.rules).side_doors
    }
}

/// What a plan is, leaving out how a room file happens to be written.
fn summary(plan: &DungeonPlan) -> String {
    plan.rooms
        .iter()
        .map(|r| {
            let exits = r.layout.exits.iter();
            let exits: Vec<_> = exits.map(|e| (e.target_room, e.locked_by)).collect();
            let items = r.layout.items.iter();
            let items: Vec<_> = items.map(|i| (i.item, i.position)).collect();
            let charms = r.layout.charms.iter();
            let charms: Vec<_> = charms.map(|c| (&c.charm, c.position)).collect();
            format!(
                "{:?} {:?} {} {exits:?} {items:?} {charms:?};",
                r.instance, r.piece, r.mirrored
            )
        })
        .collect()
}

/// Everything about a plan but where its locks and keys are.
fn rooms_and_charms(plan: &DungeonPlan) -> String {
    plan.rooms
        .iter()
        .map(|r| {
            let exits: Vec<_> = r.layout.exits.iter().map(|e| e.target_room).collect();
            format!(
                "{:?} {:?} {} {exits:?} {:?};",
                r.instance, r.piece, r.mirrored, r.layout.charms
            )
        })
        .collect()
}

fn locks_in(plan: &DungeonPlan) -> usize {
    let exits = plan.rooms.iter().flat_map(|room| &room.layout.exits);
    exits.filter(|exit| exit.locked_by.is_some()).count()
}

#[test]
fn at_zero_the_plans_are_the_ones_built_before_side_locks() {
    // Taken from the generator as it was before `side_lock_percent` existed, seeds 0 to 199.
    for (case, before) in [
        (Case::keys_only(), 0x2346_1c64_15b2_606b_u64),
        (Case::charms(), 0xf52c_4cad_9db9_e05e),
    ] {
        assert_eq!(case.rules.side_lock_percent, 0.0);
        let all: String = (0..200).map(|seed| summary(&case.plan(seed))).collect();
        assert_eq!(fnv1a(all.as_bytes()), before, "{}", case.name);
    }
}

#[test]
fn every_plan_with_side_locks_follows_the_rules_and_attempts_stay_low() {
    for (case, bound) in [
        (Case::keys_only().at(100.0), 3.0),
        (Case::charms().at(100.0), 5.0),
        (Case::charms().at(40.0), 5.0),
    ] {
        let (mut attempts, mut with_side, mut side, mut locks) = (0u64, 0, 0, 0);
        for seed in 0..2000 {
            let plan = case.plan(seed);
            let doors = case.side_doors(&plan);
            attempts += u64::from(plan.attempts);
            with_side += usize::from(!doors.is_empty());
            side += doors.len();
            locks += locks_in(&plan);
        }
        let mean = attempts as f64 / 2000.0;
        eprintln!(
            "{} at {}: {with_side} of 2000 plans have a side lock ({side} of {locks} locks), \
             mean attempts {mean:.3}",
            case.name, case.rules.side_lock_percent
        );
        assert!(mean < bound, "{}: mean attempts {mean}", case.name);
        assert!(
            with_side >= 100,
            "{}: only {with_side} side locks",
            case.name
        );
    }
}

#[test]
fn a_higher_chance_moves_more_locks_and_nothing_else() {
    for make in [Case::keys_only, Case::charms] {
        let (none, some, all) = (make(), make().at(40.0), make().at(100.0));
        let mut moved = [0, 0];
        for seed in 0..400 {
            let before = none.plan(seed);
            for (place, case) in [&some, &all].into_iter().enumerate() {
                let after = case.plan(seed);
                assert_eq!(after.attempts, before.attempts, "seed {seed}");
                assert_eq!(
                    rooms_and_charms(&after),
                    rooms_and_charms(&before),
                    "seed {seed}"
                );
                assert_eq!(locks_in(&after), locks_in(&before), "seed {seed}");
                moved[place] += case.side_doors(&after).len();
            }
        }
        assert!(0 < moved[0] && moved[0] < moved[1], "{moved:?}");
    }
}

#[test]
fn a_side_lock_guards_a_charm_or_a_later_key() {
    let case = Case::charms().at(100.0);
    let (mut charm, mut key) = (0, 0);
    for seed in 0..300 {
        let plan = case.plan(seed);
        for door in case.side_doors(&plan) {
            let room = plan.room(door).unwrap();
            charm += usize::from(!room.layout.charms.is_empty());
            let items = room.layout.items.iter();
            key += usize::from(items.into_iter().any(|i| matches!(i.item, Item::Key(_))));
        }
    }
    assert!(charm > 0, "no side lock guards a charm");
    assert!(key > 0, "no side lock guards a key");
}

#[test]
fn with_one_key_and_no_charm_there_is_nothing_to_guard() {
    let mut case = Case::keys_only().at(100.0);
    case.rules.keys = CountRange { min: 1, max: 1 };
    for seed in 0..200 {
        let plan = case.plan(seed);
        assert!(case.side_doors(&plan).is_empty(), "seed {seed}");
    }
}

#[test]
fn the_percentage_is_validated_by_name_and_left_out_is_zero() {
    for bad in [-0.1, 100.1, f32::NAN, f32::INFINITY] {
        let rules = GeneratorRules {
            side_lock_percent: bad,
            ..pieces::rules()
        };
        let why = rules.validate().expect_err("a bad percentage");
        assert!(why.contains("generator.side_lock_percent"), "{why}");
    }
    for good in [0.0, 40.0, 100.0] {
        let rules = GeneratorRules {
            side_lock_percent: good,
            ..pieces::rules()
        };
        rules.validate().expect("a good percentage");
    }
    let empty: GeneratorRules = ron::from_str("()").expect("an empty section");
    assert_eq!(empty.side_lock_percent, 0.0);
    let set: GeneratorRules = ron::from_str("(side_lock_percent: 40.0)").expect("a set one");
    assert_eq!(set.side_lock_percent, 40.0);
}

// ---- the rule check itself must be able to fail ----

/// A plan with a side lock whose room holds a charm and no key.
fn plan_with_a_charm_behind_a_door(case: &Case) -> (DungeonPlan, RoomId) {
    (0..500)
        .find_map(|seed| {
            let plan = case.plan(seed);
            let door = case.side_doors(&plan).into_iter().find(|door| {
                let layout = &plan.room(*door).unwrap().layout;
                !layout.charms.is_empty() && layout.items.is_empty() && layout.exits.len() == 1
            })?;
            Some((plan, door))
        })
        .expect("a charm behind a side door in 500 seeds")
}

#[test]
#[should_panic(expected = "guards nothing")]
fn the_rule_check_notices_a_side_lock_with_nothing_behind_it() {
    let case = Case::charms().at(100.0);
    let (mut plan, door) = plan_with_a_charm_behind_a_door(&case);
    let room = plan.rooms.iter_mut().find(|room| room.instance == door);
    room.unwrap().layout.charms.clear();
    case.side_doors(&plan);
}

#[test]
#[should_panic(expected = "a lock off the spine")]
fn the_rule_check_refuses_a_side_lock_when_the_chance_is_zero() {
    let case = Case::charms().at(100.0);
    let (plan, _) = plan_with_a_charm_behind_a_door(&case);
    case.at(0.0).side_doors(&plan);
}
