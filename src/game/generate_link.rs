//! How `GameState` owns generated runs (`crate::dungeon_gen`, `docs/dungeon-gen.md`): what F4's
//! "Generate next run" says, the plan of the run in progress, and the step of `start_run` that
//! makes it.
//!
//! The plan is made once, when a run starts, from the pieces as the room files hold them (never
//! from the rooms in play), the hub's layout, `run.ron`, the `generator` rules, the charms the
//! player does not start with (`findable_charms`) and the run's seed, and kept for the run's life, through its result screen: every rebuild in the run (F5)
//! builds the same world from it (`world_load::generated`). The hub phase, a game with no hub, a
//! test room and the world after the result screen's Continue never have one, so they play the
//! authored rooms. A run whose plan cannot be made does not start.
use super::world_load::generated::{findable_charms, read_sources};
use super::GameState;
use crate::dungeon_gen::{generate_with_charms, DungeonPlan};
use crate::variety::{decide_generation, GenerateChoice};

/// F4's choice for the next run and the plan of the run in progress.
#[derive(Debug, Default)]
pub(super) struct GenerateState {
    pub(super) choice: GenerateChoice,
    /// The plan of the run in progress, or whose result screen is showing.
    pub(super) plan: Option<DungeonPlan>,
}

impl GameState {
    /// What F4's "Generate next run" says. It is not a file and not saved.
    pub fn generate_choice(&self) -> GenerateChoice {
        self.run.generate.choice
    }

    /// Sets what the next runs do (F4's "Generate next run"). A run already going keeps its own
    /// dungeon. In the hub the reason an earlier start failed (`start_failure`) is about the old
    /// choice, so it goes.
    pub fn set_generate_choice(&mut self, choice: GenerateChoice) {
        self.run.generate.choice = choice;
        self.clear_hub_message();
    }

    /// Why the last attempt to start a run failed ("Could not start the run: the pool has no
    /// Start piece"), while the player is back in the hub after it. The hub shows it, because
    /// the player is put back at the hub's spawn and would not otherwise know the door did not
    /// open a dungeon. The next start or a new "Generate next run" choice clears it. During a run
    /// and on its result screen the message is the result screen's own (`run_message`).
    pub fn start_failure(&self) -> Option<&str> {
        self.in_hub().then(|| self.run_message()).flatten()
    }

    /// True while a run built by the generator is in progress, or its result screen is showing.
    /// False in the hub, in a game with no hub and in a test room.
    pub fn run_generated(&self) -> bool {
        self.live_run() && self.run.generate.plan.is_some()
    }

    /// The plan of the live run (`run_generated`): which pieces it is made of, where each key and
    /// ability lies.
    pub fn run_plan(&self) -> Option<&DungeonPlan> {
        self.run_generated()
            .then_some(self.run.generate.plan.as_ref())
            .flatten()
    }

    /// F2 and Open room refuse while the run in progress is generated, or flipped. The editor
    /// reads the room files, so it would show rooms that are not the ones being played, and Save
    /// would rebuild the world from the files and put them over the generated rooms. The hub, a
    /// fixed unflipped run and a test room are not affected. The message says what to do, as the
    /// flipped run's does.
    pub(super) fn refuse_editor_during_run(&self) -> Result<(), String> {
        if self.run_generated() {
            return Err(
                "this run is a generated dungeon, and the editor works on the room files, not on \
                 the rooms being played: abandon the run from the pause menu, or set Generate \
                 next run to Never in F4 and start a new run, then open the editor"
                    .into(),
            );
        }
        self.refuse_editor_when_flipped()
    }

    /// The plan for the run that starts with `seed`, or `None` when the fixed dungeon is played.
    /// F4's choice and `variety.ron` decide (`decide_generation`); nothing is read from the room
    /// files unless one of them may say yes. A plan the generator cannot make comes back as its
    /// reason, and the run does not start.
    pub(super) fn plan_run(&self, seed: u64) -> Result<Option<DungeonPlan>, String> {
        let Some(hub) = self.run.config.hub_room else {
            return Ok(None);
        };
        let rules = self.variety_rules().generator;
        let choice = self.run.generate.choice;
        if !decide_generation(choice, &rules, true) {
            return Ok(None);
        }
        let live_hub = self.rooms.iter().find(|room| room.id == hub);
        let sources = read_sources(&self.assets, hub, live_hub)?;
        if !decide_generation(choice, &rules, sources.has_ends()) {
            return Ok(None);
        }
        generate_with_charms(
            &sources.pieces,
            &sources.hub,
            &self.run.config,
            &rules,
            &findable_charms(&self.charms),
            seed,
        )
        .map(Some)
        .map_err(|error| error.to_string())
    }
}
