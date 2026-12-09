//! The generated-dungeon preview with charms (`docs/dungeon-gen.md`): the charms a run can find
//! come in with the inputs, the plan is the one a run builds for the same seed, and the view lists
//! each charm laid and its room. Built from the fixture pool; the window is tested with the
//! editor panel.
mod support;

use hollow_steps::charms::CharmCatalog;
use hollow_steps::dungeon_gen::generate_with_charms;
use hollow_steps::dungeon_preview::{outcome_for, Outcome, PlanView, PreviewInputs};
use hollow_steps::editor::RoomLayout;
use hollow_steps::room::RoomId;
use hollow_steps::variety::generator::CountRange;
use hollow_steps::variety::GeneratorRules;
use support::pieces;

fn catalog() -> CharmCatalog {
    let charm = |id: &str, name: &str, owned: bool| {
        format!(
            "(id: \"{id}\", name: \"{name}\", description: \"x\", mana_cost: 5.0, \
             effect: MaxHealth(5), color: (1, 2, 3, 255), owned_at_start: {owned})"
        )
    };
    let file = format!(
        "(charms: [{}, {}, {}, {}])",
        charm("tide", "Tide Charm", false),
        charm("ember", "Ember Charm", true),
        charm("gale", "Gale Charm", false),
        charm("moss", "Moss Charm", false)
    );
    CharmCatalog::from_ron(&file, 100.0).unwrap()
}

fn rooms() -> Vec<(RoomId, RoomLayout)> {
    let mut rooms = pieces::charm_pool();
    rooms.push(pieces::hub());
    rooms
}

fn rules(min: i32, max: i32) -> GeneratorRules {
    GeneratorRules {
        charms: CountRange { min, max },
        ..pieces::rules()
    }
}

fn inputs(min: i32, max: i32) -> PreviewInputs {
    PreviewInputs::of(rooms(), pieces::config(), rules(min, max)).with_charms(catalog().charms())
}

fn view(inputs: &PreviewInputs, seed: u64) -> PlanView {
    match outcome_for(seed, inputs) {
        Outcome::Plan(view) => view,
        other => panic!("seed {seed}: {other:?}"),
    }
}

#[test]
fn the_inputs_carry_the_charms_not_owned_at_the_start_sorted_by_id() {
    let found = inputs(1, 2).charms;
    assert_eq!(
        found,
        [
            ("gale".to_owned(), "Gale Charm".to_owned()),
            ("moss".to_owned(), "Moss Charm".to_owned()),
            ("tide".to_owned(), "Tide Charm".to_owned()),
        ]
    );
    let plain = PreviewInputs::of(rooms(), pieces::config(), pieces::rules());
    assert!(plain.charms.is_empty(), "no charms until they are given");
}

#[test]
fn the_view_lists_each_charm_laid_with_its_name_and_the_room_it_lies_in() {
    let inputs = inputs(1, 2);
    let ids = ["gale", "moss", "tide"].map(str::to_owned);
    let mut seen_two = false;
    for seed in 0..60 {
        let view = view(&inputs, seed);
        let plan = generate_with_charms(
            &inputs.pieces,
            &pieces::hub(),
            &pieces::config(),
            &inputs.rules,
            &ids,
            seed,
        )
        .unwrap();
        let laid: Vec<_> = plan
            .rooms
            .iter()
            .flat_map(|room| room.layout.charms.iter().map(move |c| (room, c)))
            .collect();
        assert_eq!(view.charms.len(), laid.len(), "seed {seed}");
        assert!((1..=2).contains(&view.charms.len()), "seed {seed}");
        seen_two |= view.charms.len() == 2;
        for (listed, (room, charm)) in view.charms.iter().zip(&laid) {
            let name = format!("{} Charm", capitalized(&charm.charm));
            assert_eq!(listed.what, name, "seed {seed}");
            let own = inputs.pieces.iter().find(|(id, _)| *id == room.piece);
            let title = own.unwrap().1.name.clone().unwrap();
            assert_eq!(listed.room, title, "seed {seed}");
            assert_eq!(listed.line(), format!("{name} in {title}"));
        }
    }
    assert!(seen_two, "a range of 1 to 2 gives two charms sometimes");
}

fn capitalized(id: &str) -> String {
    let mut chars = id.chars();
    chars
        .next()
        .map(|first| first.to_uppercase().chain(chars).collect())
        .unwrap_or_default()
}

#[test]
fn keys_and_abilities_are_listed_apart_from_the_charms() {
    let inputs = inputs(1, 2);
    for seed in 0..30 {
        let view = view(&inputs, seed);
        assert!(
            view.pickups.iter().all(|p| !p.what.contains("Charm")),
            "seed {seed}: {:?}",
            view.pickups
        );
    }
}

#[test]
fn without_charms_given_or_asked_for_the_view_has_none() {
    let none = PreviewInputs::of(rooms(), pieces::config(), rules(1, 2));
    let asked_for_none = inputs(0, 0);
    for inputs in [none, asked_for_none] {
        for seed in 0..30 {
            assert!(view(&inputs, seed).charms.is_empty(), "seed {seed}");
        }
    }
}

#[test]
fn a_minimum_the_pool_cannot_hold_is_the_failure_the_window_shows() {
    let mut inputs = PreviewInputs::of(
        {
            let mut rooms = pieces::pool();
            rooms.push(pieces::hub());
            rooms
        },
        pieces::config(),
        rules(1, 1),
    )
    .with_charms(catalog().charms());
    match outcome_for(1, &inputs) {
        Outcome::Failed(text) => {
            assert!(
                text.contains("charms.min is 1 but only 0 Charm slots exist"),
                "{text}"
            )
        }
        other => panic!("{other:?}"),
    }
    inputs.charms.clear();
    assert!(matches!(outcome_for(1, &inputs), Outcome::Plan(_)));
}
