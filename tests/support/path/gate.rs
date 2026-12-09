//! The gate check built on the sweep: is a gate's claim ("this crossing needs `lack`") still true
//! with every move speed buff at its maximum? See `docs/gates.md`, "What the sweep covers".
use hollow_steps::ability::Ability;
use hollow_steps::editor::RoomLayout;
use hollow_steps::player::PlayerConfig;
use hollow_steps::reach::Reach;
use std::time::Duration;

use super::replay::{Arrival, Target};
use super::script::{Lack, Loadout};
use super::sweep::{sweep, Sweep};

/// Everything a player could hold in `room`: every ability, and the key of every locked exit.
pub fn everything_held(room: &RoomLayout) -> Loadout {
    let mut keys: Vec<u8> = room
        .exits
        .iter()
        .filter_map(|exit| exit.locked_by)
        .collect();
    keys.sort_unstable();
    keys.dedup();
    Loadout {
        abilities: Ability::ALL.to_vec(),
        keys,
    }
}

/// What a player holds who lacks `lack`. For a key that is everything but the key. For an ability
/// it is no ability at all: a gate's claim is about the jump with no ability (`docs/reach.md`, the
/// interval's `without`), and the intervals of Dash and Double Jump overlap, so a crossing that
/// another ability happens to make is a different claim and is not what this holds.
pub fn without(loadout: &Loadout, lack: Lack) -> Loadout {
    let mut less = loadout.clone();
    match lack {
        Lack::Ability(_) => less.abilities.clear(),
        Lack::Key(key) => less.keys.retain(|held| *held != key),
    }
    less
}

/// The answer of `check_gate_holds_at_max_buffs`.
#[derive(Clone, Debug)]
pub enum GateCheck {
    /// The base player gets there with everything held, and the buffed one finds no way without
    /// `lack` (and no ability): the claim stands as far as the family goes.
    Held { with: Sweep, without: Sweep },
    /// The base player finds no way with everything held: the family is too narrow for this
    /// crossing, so it says nothing about the gate. Reported, not a failure.
    NotCovered { with: Sweep },
    /// The buffed player gets there without `lack`: the gate is open to it.
    NotHeld { with: Sweep, without: Sweep },
}

impl GateCheck {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Held { .. } => "held",
            Self::NotCovered { .. } => "not covered",
            Self::NotHeld { .. } => "not held",
        }
    }

    /// Time spent on both sweeps.
    pub fn elapsed(&self) -> Duration {
        match self {
            Self::NotCovered { with } => with.elapsed,
            Self::Held { with, without } | Self::NotHeld { with, without } => {
                with.elapsed + without.elapsed
            }
        }
    }

    /// What was found, in words, for a report or a failure.
    pub fn report(&self, lack: Lack) -> String {
        let found = |sweep: &Sweep| {
            sweep.found.as_ref().map_or("none".to_owned(), |f| {
                format!(
                    "{}: {} (tick {}, script {} of {})",
                    f.member.how(),
                    f.member.text(),
                    f.tick,
                    sweep.tried,
                    sweep.family
                )
            })
        };
        let thinned = |sweep: &Sweep| match sweep.widen {
            1 => String::new(),
            k => format!(
                " (steps widened {k} times: {} scripts of {})",
                sweep.family, sweep.natural
            ),
        };
        match self {
            Self::Held { with, without } => format!(
                "held: with everything at base stats: {}; without {lack} at maximum buffs none of \
                 {} scripts{} gets there, the longest jump {:.0} px",
                found(with), without.tried, thinned(without), without.longest_jump
            ),
            Self::NotCovered { with } => format!(
                "not covered: no script of {} reaches the target at base stats holding everything{}; \
                 the longest jump {:.0} px",
                with.tried, thinned(with), with.longest_jump
            ),
            Self::NotHeld { without, .. } => format!(
                "not held: without {lack} at maximum buffs a script gets there: {}; the longest \
                 jump the sweep managed {:.0} px",
                found(without), without.longest_jump
            ),
        }
    }
}

/// Is the gate's claim ("this crossing needs `lack`") still true with every move speed buff at its
/// maximum? (1) The sweep holding everything at the base config (`PlayerConfig::default()`, the
/// shipped tuning the path scripts play at) must find a way, or the answer is `NotCovered`. (2) The
/// sweep without `lack` at `buffed` (build it with `hollow_steps::reach::buffed_player`) must find
/// none, or the answer is `NotHeld`; what it holds is `without`: for an ability, no ability.
pub fn check_gate_holds_at_max_buffs(
    room: &RoomLayout,
    arrival: Arrival,
    target: Target,
    lack: impl Into<Lack>,
    buffed: &PlayerConfig,
) -> GateCheck {
    let lack = lack.into();
    let everything = everything_held(room);
    let with = sweep(room, arrival, target, &everything, &PlayerConfig::default());
    if with.found.is_none() {
        return GateCheck::NotCovered { with };
    }
    let without = sweep(room, arrival, target, &without(&everything, lack), buffed);
    if without.found.is_some() {
        GateCheck::NotHeld { with, without }
    } else {
        GateCheck::Held { with, without }
    }
}

/// `check_gate_holds_at_max_buffs` that panics with the report when the gate is not held, and
/// otherwise gives the answer back (`Held`, or `NotCovered` for the caller to report).
pub fn assert_gate_holds_at_max_buffs(
    room: &RoomLayout,
    arrival: Arrival,
    target: Target,
    lack: impl Into<Lack>,
    buffed: &PlayerConfig,
) -> GateCheck {
    let lack = lack.into();
    let check = check_gate_holds_at_max_buffs(room, arrival, target, lack, buffed);
    if let GateCheck::NotHeld { .. } = check {
        let numbers = hollow_steps::reach::Reach::of(buffed);
        panic!(
            "the gate is not held at maximum buffs\nfrom {}, to {}\n{}\nReach::of(buffed): jump {:.0} px, \
             dash jump {:.0} px, double jump {:.0} px far and {:.0} px high",
            arrival.describe(),
            target.describe(room),
            check.report(lack),
            numbers.jump_distance,
            numbers.dash_jump_distance,
            numbers.double_jump_distance,
            numbers.double_jump_height,
        );
    }
    check
}
