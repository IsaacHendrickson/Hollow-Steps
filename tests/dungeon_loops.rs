//! Loops (`generator.loops`, `docs/dungeon-gen.md`) on the fixture pool: at 0 nothing changes,
//! above it links are added between rooms far apart on the tree, and every plan still follows the
//! rules, passes the checker and fits on the map.
mod support;

use std::collections::HashSet;

use hollow_steps::dungeon_gen::{generate_with_charms, DungeonPlan, GenError};
use hollow_steps::dungeon_map::{MapLayout, MapRoomInput};
use hollow_steps::dungeon_preview::{outcome_for, Outcome, PlanView, PreviewInputs};
use hollow_steps::editor::RoomLayout;
use hollow_steps::gates::ExitRef;
use hollow_steps::piece::PieceRole;
use hollow_steps::room::RoomId;
use hollow_steps::seed::fnv1a;
use hollow_steps::variety::generator::CountRange;
use hollow_steps::variety::GeneratorRules;
use support::pieces::{self, Side};
use support::plan_rules::assert_plan_valid;

/// A pool, the rules it is built with and the charms it may hand out.
#[derive(Clone)]
struct Case {
    name: &'static str,
    pool: Vec<(RoomId, RoomLayout)>,
    rules: GeneratorRules,
    charms: Vec<String>,
}

impl Case {
    fn keys_only() -> Self {
        Self {
            name: "keys only",
            pool: pieces::pool(),
            rules: pieces::rules(),
            charms: Vec::new(),
        }
    }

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

    fn side_locks() -> Self {
        let mut case = Self::charms();
        case.name = "side locks";
        case.rules.side_lock_percent = 100.0;
        case
    }

    /// A run that must have a loop is drawn again until it has one, which takes more tries than
    /// the fixture rules allow.
    fn with_loops(mut self, min: i32, max: i32) -> Self {
        self.rules.loops = CountRange { min, max };
        if min > 0 {
            self.rules.attempts = 2000;
        }
        self
    }

    fn generate(&self, seed: u64) -> Result<DungeonPlan, GenError> {
        generate_with_charms(
            &self.pool,
            &pieces::hub(),
            &pieces::config(),
            &self.rules,
            &self.charms,
            seed,
        )
    }

    fn plan(&self, seed: u64) -> DungeonPlan {
        self.generate(seed)
            .unwrap_or_else(|error| panic!("{}, seed {seed}: {error}", self.name))
    }

    fn check(&self, plan: &DungeonPlan) {
        let (hub, config) = (pieces::hub(), pieces::config());
        assert_plan_valid(plan, &self.pool, &hub, &config, &self.rules);
    }
}

/// Everything about a plan that play or the checker reads, but the rooms' terrain.
fn summary(plan: &DungeonPlan) -> String {
    let rooms: String = plan
        .rooms
        .iter()
        .map(|r| {
            let exits = r.layout.exits.iter();
            let exits: Vec<_> = exits
                .map(|e| (ExitRef::of(e), e.target_room, e.locked_by, e.spawn))
                .collect();
            let items = r.layout.items.iter();
            let items: Vec<_> = items.map(|i| (i.item, i.position)).collect();
            let charms = r.layout.charms.iter();
            let charms: Vec<_> = charms.map(|c| (&c.charm, c.position)).collect();
            format!(
                "{:?} {:?} {} {exits:?} {items:?} {charms:?} {:?};",
                r.instance, r.piece, r.mirrored, r.layout.gates
            )
        })
        .collect();
    format!("{rooms}{}", plan.attempts)
}

/// How many links lie between two rooms of a plan with no loops (breadth first).
fn links_apart(tree: &DungeonPlan, from: RoomId, to: RoomId) -> usize {
    let mut seen = vec![(from, 0)];
    let mut next = 0;
    while next < seen.len() {
        let (here, far) = seen[next];
        next += 1;
        if here == to {
            return far;
        }
        for exit in &tree.room(here).unwrap().layout.exits {
            if !seen.iter().any(|(room, _)| *room == exit.target_room) {
                seen.push((exit.target_room, far + 1));
            }
        }
    }
    panic!("{to:?} is not reached from {from:?}");
}

#[test]
fn at_zero_the_plans_are_the_ones_built_before_loops() {
    // Taken from the generator as it was before `loops` existed, seeds 0 to 199.
    for (case, before) in [
        (Case::keys_only(), 0x7804_fc4c_3558_66b2_u64),
        (Case::charms(), 0x5f34_6f1f_d806_be50),
        (Case::side_locks(), 0x0337_4c66_2387_df1a),
    ] {
        assert_eq!(case.rules.loops, CountRange { min: 0, max: 0 });
        let all: String = (0..200)
            .map(|seed| {
                let plan = case.plan(seed);
                assert!(plan.loops.is_empty(), "seed {seed}");
                summary(&plan)
            })
            .collect();
        assert_eq!(fnv1a(all.as_bytes()), before, "{}", case.name);
    }
}

#[test]
fn every_plan_with_loops_follows_the_rules_and_passes_the_checker() {
    for case in [
        Case::keys_only().with_loops(0, 4),
        Case::side_locks().with_loops(0, 4),
        Case::keys_only().with_loops(1, 4),
        Case::side_locks().with_loops(1, 2),
    ] {
        let (mut attempts, mut looped, mut loops) = (0u64, 0, 0);
        for seed in 0..2000 {
            let plan = case.plan(seed);
            case.check(&plan);
            attempts += u64::from(plan.attempts);
            looped += usize::from(!plan.loops.is_empty());
            loops += plan.loops.len();
        }
        let mean = attempts as f64 / 2000.0;
        eprintln!(
            "{}: {looped} of 2000 plans have a loop ({loops} in all), mean attempts {mean:.3}",
            case.name
        );
        // Loops need spare exits, so with none asked for many trees get none.
        if case.rules.loops.min > 0 {
            assert_eq!(looped, 2000, "{}", case.name);
        } else {
            assert!(looped >= 150, "{}: only {looped} with a loop", case.name);
        }
    }
}

#[test]
fn loops_only_add_links_between_rooms_that_are_not_neighbours() {
    for (with, without) in [
        (Case::keys_only().with_loops(0, 4), Case::keys_only()),
        (Case::side_locks().with_loops(0, 4), Case::side_locks()),
    ] {
        let mut added = 0;
        for seed in 0..500 {
            let (plan, tree) = (with.plan(seed), without.plan(seed));
            assert_eq!(plan.attempts, tree.attempts, "seed {seed}");
            assert_eq!(plan.rooms.len(), tree.rooms.len(), "seed {seed}");
            for (now, was) in plan.rooms.iter().zip(&tree.rooms) {
                let same =
                    |r: &hollow_steps::dungeon_gen::PlannedRoom| (r.instance, r.piece, r.mirrored);
                assert_eq!(same(now), same(was), "seed {seed}");
                assert_eq!(now.layout.items, was.layout.items, "seed {seed}");
                assert_eq!(now.layout.charms, was.layout.charms, "seed {seed}");
                assert_eq!(now.layout.gates, was.layout.gates, "seed {seed}");
                // Every exit of the tree is still there, to the same room, locked the same.
                for old in &was.layout.exits {
                    let kept = now.layout.exits.iter().any(|new| {
                        ExitRef::of(new) == ExitRef::of(old)
                            && new.target_room == old.target_room
                            && new.locked_by == old.locked_by
                    });
                    assert!(kept, "seed {seed}: {:?} lost an exit", now.instance);
                }
                let ends = plan.loops.iter();
                let extra = ends
                    .filter(|(a, b)| *a == now.instance || *b == now.instance)
                    .count();
                assert_eq!(
                    now.layout.exits.len(),
                    was.layout.exits.len() + extra,
                    "seed {seed}"
                );
            }
            for &(a, b) in &plan.loops {
                let apart = links_apart(&tree, a, b);
                assert!(apart >= 3, "seed {seed}: {a:?} and {b:?} are {apart} apart");
            }
            added += plan.loops.len();
        }
        assert!(added >= 40, "{}: only {added} loops", with.name);
    }
}

#[test]
fn a_map_with_loops_keeps_one_room_to_a_cell_and_draws_them_two_way() {
    let case = Case::side_locks().with_loops(1, 4);
    for seed in 0..2000 {
        let plan = case.plan(seed);
        let inputs: Vec<_> = plan
            .catalog()
            .iter()
            .map(|(id, layout)| MapRoomInput::from_layout(*id, layout))
            .collect();
        let map = MapLayout::build(&inputs);
        assert!(map.conflicts.is_empty(), "seed {seed}: {:?}", map.conflicts);
        let cells: HashSet<_> = map.rooms.iter().map(|room| room.cell).collect();
        assert_eq!(cells.len(), inputs.len(), "seed {seed}: a shared cell");
        for &(a, b) in &plan.loops {
            for (from, to) in [(a, b), (b, a)] {
                let link = map.links.iter().find(|l| l.from == from && l.to == to);
                assert!(link.is_some_and(|l| !l.one_way), "seed {seed}");
            }
        }
    }
}

fn preview(case: &Case, seed: u64) -> PlanView {
    let mut catalog = vec![pieces::hub()];
    catalog.extend(case.pool.clone());
    let inputs = PreviewInputs::of(catalog, pieces::config(), case.rules);
    match outcome_for(seed, &inputs) {
        Outcome::Plan(view) => view,
        other => panic!("seed {seed}: {other:?}"),
    }
}

#[test]
fn the_preview_draws_the_extra_link() {
    let (with, without) = (Case::keys_only().with_loops(1, 1), Case::keys_only());
    // A seed whose loop needs no redraw, so both previews have the same rooms.
    let seed = (0..200)
        .find(|&seed| with.plan(seed).attempts == without.plan(seed).attempts)
        .expect("a seed with a loop on the first try");
    let (looped, tree) = (preview(&with, seed), preview(&without, seed));
    assert_eq!(looped.rooms, tree.rooms);
    // One loop is two exits, one each way.
    assert_eq!(looped.map.links.len(), tree.map.links.len() + 2);
    let (a, b) = with.plan(seed).loops[0];
    let drawn = |view: &PlanView| {
        let links = view.map.links.iter();
        links
            .filter(|l| (l.from == a && l.to == b) || (l.from == b && l.to == a))
            .count()
    };
    assert_eq!((drawn(&looped), drawn(&tree)), (2, 0));
}

#[test]
fn loops_min_is_kept() {
    let case = Case::keys_only().with_loops(2, 4);
    for seed in 0..100 {
        let plan = case.plan(seed);
        assert!(plan.loops.len() >= 2, "seed {seed}");
        case.check(&plan);
    }
}

#[test]
fn a_pool_with_no_spare_exit_says_so() {
    let room = |id, tag, role, sides: &[Side]| {
        pieces::room(id, tag, "R")
            .piece(role, 1)
            .exits(sides)
            .build()
    };
    let mut case = Case::keys_only().with_loops(1, 1);
    case.pool = vec![
        room(RoomId::First, 1, PieceRole::Start, &[Side::Right]),
        room(RoomId::Boss, 2, PieceRole::Boss, &[Side::Left, Side::Right]),
        room(
            RoomId::Custom(3),
            3,
            PieceRole::Middle,
            &[Side::Left, Side::Right],
        ),
    ];
    case.rules.rooms = CountRange { min: 3, max: 3 };
    case.rules.spine = CountRange { min: 2, max: 3 };
    case.rules.keys = CountRange { min: 0, max: 0 };
    let error = case.generate(1).unwrap_err();
    // The Boss piece's second exit does not count, and the corridor has one to spare.
    assert!(
        matches!(error, GenError::NotEnoughSpareExits { need: 1, have: 1 }),
        "{error:?}"
    );
    assert_eq!(
        error.to_string(),
        "loops.min is 1 but the pool has only 1 spare exit (a loop takes two; a room's first \
         exit, Boss pieces and pieces with gates do not count)"
    );
}

#[test]
fn rooms_too_close_for_a_loop_say_so_after_the_attempts() {
    // Two corridors have a spare exit each, but in three rooms no two are three links apart.
    let room = |id, tag, role, sides: &[Side]| {
        pieces::room(id, tag, "R")
            .piece(role, 1)
            .exits(sides)
            .build()
    };
    let corridor = |id, tag| {
        room(
            RoomId::Custom(id),
            tag,
            PieceRole::Middle,
            &[Side::Left, Side::Right],
        )
    };
    let mut case = Case::keys_only().with_loops(1, 1);
    case.pool = vec![
        room(RoomId::First, 1, PieceRole::Start, &[Side::Right]),
        room(RoomId::Boss, 2, PieceRole::Boss, &[Side::Left]),
        corridor(3, 3),
        corridor(4, 4),
    ];
    case.rules.rooms = CountRange { min: 3, max: 3 };
    case.rules.spine = CountRange { min: 3, max: 3 };
    case.rules.keys = CountRange { min: 0, max: 0 };
    case.rules.mirror_percent = 0.0;
    case.rules.attempts = 20;
    let error = case.generate(1).unwrap_err().to_string();
    assert!(
        error.contains("loops.min is 1 but the rooms joined allow only 0 loops"),
        "{error}"
    );
}

#[test]
fn the_range_is_validated_by_name_and_left_out_is_zero() {
    for (min, max) in [(-1, 0), (0, 5), (3, 2)] {
        let rules = Case::keys_only().with_loops(min, max).rules;
        let why = rules.validate().expect_err("a bad range");
        assert!(why.contains("generator.loops"), "{why}");
    }
    Case::keys_only()
        .with_loops(0, 4)
        .rules
        .validate()
        .expect("the widest range");
    let empty: GeneratorRules = ron::from_str("()").expect("an empty section");
    assert_eq!(empty.loops, CountRange { min: 0, max: 0 });
    let set: GeneratorRules = ron::from_str("(loops: (min: 1, max: 3))").expect("a set one");
    assert_eq!(set.loops, CountRange { min: 1, max: 3 });
}

// ---- the rule check itself must be able to fail ----

fn a_plan_with_a_loop(case: &Case) -> DungeonPlan {
    (0..200)
        .map(|seed| case.plan(seed))
        .find(|plan| !plan.loops.is_empty())
        .expect("a loop in 200 seeds")
}

#[test]
#[should_panic(expected = "not a tree")]
fn the_rule_check_notices_a_loop_the_plan_does_not_list() {
    let case = Case::keys_only().with_loops(1, 1);
    let mut plan = a_plan_with_a_loop(&case);
    plan.loops.clear();
    let mut rules = case.rules;
    rules.loops = CountRange { min: 0, max: 1 };
    let (hub, config) = (pieces::hub(), pieces::config());
    assert_plan_valid(&plan, &case.pool, &hub, &config, &rules);
}

#[test]
#[should_panic(expected = "goes around the door")]
fn the_rule_check_notices_a_loop_round_a_locked_door() {
    let mut case = Case::keys_only().with_loops(1, 1);
    case.rules.keys = CountRange { min: 0, max: 0 };
    let mut plan = a_plan_with_a_loop(&case);
    // Lock the first door on the tree way from the start to one end of the loop: the other end
    // is then a way in that needs no key.
    let start = pieces::config().start_room;
    let (a, b) = plan.loops[0];
    let mut without = plan.clone();
    for room in &mut without.rooms {
        let here = room.instance;
        room.layout.exits.retain(|exit| {
            !((here, exit.target_room) == (a, b) || (here, exit.target_room) == (b, a))
        });
    }
    let end = if links_apart(&without, start, a) >= links_apart(&without, start, b) {
        a
    } else {
        b
    };
    let up = without.room(end).unwrap().layout.exits.iter();
    let parent = up
        .map(|exit| exit.target_room)
        .find(|&next| links_apart(&without, start, next) + 1 == links_apart(&without, start, end))
        .expect("a way back to the start");
    let room = plan.rooms.iter_mut().find(|room| room.instance == parent);
    let exit = room.unwrap().layout.exits.iter_mut();
    exit.into_iter()
        .find(|exit| exit.target_room == end)
        .unwrap()
        .locked_by = Some(1);
    case.check(&plan);
}
