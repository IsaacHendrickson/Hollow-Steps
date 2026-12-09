//! The sweep: a family of jump scripts tried on a room, to find a way to a target or to find that
//! none of them gets there (`docs/gates.md`, "What the sweep covers"; the gate check built on it is
//! `gate.rs`). A gate's own script proves the mark at base stats with one hand-made path; the sweep
//! tries many, so a gate can be checked at maximum move speed, where every jump is longer.
//!
//! The family, for each heading (right and left): run for `a` ticks, press jump and hold it for
//! `h` ticks, keep running until the script's time limit. `a` runs from 0 to the longest run the
//! room allows from the arrival (steps of 1), `h` from 1 to the full jump hold (steps of 2). With
//! Dash held there is also the variant that presses dash `d` ticks after the jump, and with Double
//! Jump held the one that presses jump again `d` ticks after the first (the second press held for
//! the full hold), `d` from 0 to 40 or the full jump hold if that is longer (steps of 2): the best
//! second key comes near the top of the jump, which is later than 40 ticks at the shipped numbers.
//! A family larger than `MAX_SCRIPTS` is widened (all three steps multiplied by one number).
//! A family is evidence, not proof: another input might cross.
//!
//! A replay stops as soon as its answer is settled (the target reached, a hazard touched, or the
//! player standing still after its last key), so a failed script costs a few hundred ticks, not the
//! time limit.
use std::time::{Duration, Instant};

use hollow_steps::ability::Ability;
use hollow_steps::editor::RoomLayout;
use hollow_steps::player::{Player, PlayerConfig, PlayerInput, WorldBounds};
use hollow_steps::terrain::Terrain;
use hollow_steps::timestep::FIXED_STEP_SECONDS;
use macroquad::math::{Rect, Vec2};

use super::replay::{exit_touched, replay_until, Arrival, Replay, Sample, Target, Verdict};
use super::script::{dash, jump, run_left, run_right, Heading, Loadout, PathScript, Step};

/// The most scripts one sweep plays. A larger family is widened: `a`, `h` and `d` are stepped by
/// 1, 2 and 2 ticks times one number (`Sweep::widen`), never cut short.
pub const MAX_SCRIPTS: usize = 30_000;
/// `h` goes up in steps of this many ticks (the full hold is always one of them).
const HOLD_STEP: usize = 2;
/// The second key (dash, or the air jump) comes 0 to this many ticks after the jump key, or to
/// the full jump hold when that is longer.
pub const ABILITY_DELAY_MIN_RANGE: usize = 40;
const ABILITY_DELAY_STEP: usize = 2;
/// Ticks a script runs on after crossing the room's width: room for the flight and the walk to
/// the target afterwards.
const FLIGHT_ALLOWANCE: usize = 240;
/// A body that moves less than this between two ticks is standing still.
const STILL: f32 = 0.01;
/// The longest a flat standing jump is measured for, in ticks.
const MAX_HOLD_TICKS: usize = 600;

/// What the second key of a script is, and how many ticks after the jump key it comes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Variant {
    /// Jump only.
    Plain,
    /// Press dash `after` ticks after the jump.
    Dash { after: usize },
    /// Press jump again `after` ticks after the first press.
    AirJump { after: usize },
}

/// One script of the family.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Member {
    pub heading: Heading,
    /// Ticks run before the jump.
    pub run: usize,
    /// Ticks the jump key is held.
    pub hold: usize,
    pub variant: Variant,
}

impl Member {
    /// The tick of the script's last key press (the sample tick it shows in).
    fn last_press(&self) -> usize {
        match self.variant {
            Variant::Plain => self.run + 1,
            Variant::Dash { after } | Variant::AirJump { after } => self.run + after + 2,
        }
    }

    /// Which way the script crosses: what its second key is.
    pub fn how(&self) -> &'static str {
        match self.variant {
            Variant::Plain => "a plain jump",
            Variant::Dash { .. } => "a jump and a dash",
            Variant::AirJump { .. } => "a jump and an air jump",
        }
    }

    pub fn text(&self) -> String {
        let side = if self.heading == Heading::Right {
            "right"
        } else {
            "left"
        };
        let second = match self.variant {
            Variant::Plain => String::new(),
            Variant::Dash { after } => format!(", dash {after} ticks after the jump"),
            Variant::AirJump { after } => format!(", jump again {after} ticks after the first"),
        };
        format!(
            "run {side} {} ticks, jump held {} ticks{second}",
            self.run, self.hold
        )
    }
}

/// The script that reached the target.
#[derive(Clone, Debug)]
pub struct Found {
    pub script: PathScript,
    pub member: Member,
    /// The tick of the replay it got there at.
    pub tick: usize,
}

/// What one sweep did.
#[derive(Clone, Debug)]
pub struct Sweep {
    /// The first script of the family that reached the target, if any did.
    pub found: Option<Found>,
    /// Scripts played (all of the family when none got there).
    pub tried: usize,
    /// Scripts in the family after the cap.
    pub family: usize,
    /// Scripts the family would have without the cap.
    pub natural: usize,
    /// The number the cap made the steps of `a`, `h` and `d` bigger by (1 when the family is whole).
    pub widen: usize,
    /// The longest jump any played script made, measured as `Reach::jump_distance` is: the body's
    /// leading edge where it came back to the height it left from (or landed higher), less its
    /// trailing edge where it left the ground, in px. A family that never gets there still has one.
    pub longest_jump: f32,
    pub elapsed: Duration,
}

/// The ticks of a standing jump with the key held that still rise, measured on the real `Player`:
/// holding longer changes nothing, so this is the full hold.
fn full_jump_hold(config: &PlayerConfig) -> usize {
    let terrain = Terrain::new(vec![Rect::new(-10_000.0, 0.0, 20_000.0, 10_000.0)]);
    let bounds = WorldBounds::new(-20_000.0, 20_000.0, 10_000.0).with_top(-20_000.0);
    let mut player = Player::new(Vec2::ZERO, *config);
    player.place_at(Vec2::new(0.0, -config.size.y / 2.0), bounds);
    let mut step = |pressed: bool, held: bool| {
        let input = PlayerInput {
            jump_pressed: pressed,
            jump_held: held,
            ..PlayerInput::default()
        };
        player.update_with_terrain(input, FIXED_STEP_SECONDS, bounds, &terrain);
        player.take_events();
        player.velocity().y < 0.0
    };
    step(false, false); // settles onto the floor
    let mut ticks = 0;
    let mut pressed = true;
    while ticks < MAX_HOLD_TICKS && step(pressed, true) {
        pressed = false;
        ticks += 1;
    }
    ticks.max(1)
}

fn run_step(heading: Heading, ticks: usize) -> Step {
    match heading {
        Heading::Right => run_right(ticks),
        Heading::Left => run_left(ticks),
    }
}

/// How many ticks of running from `arrival` the room allows toward `heading`: until the body that
/// has landed leaves the ground again (plus the coyote window, in which a jump still works) or
/// stands still against a wall or a hazard, or the cap. An arrival in the air is let fall first.
fn run_limit(
    room: &RoomLayout,
    arrival: Arrival,
    heading: Heading,
    config: &PlayerConfig,
    cap: usize,
) -> usize {
    let coyote = (config.coyote_seconds.max(0.0) / FIXED_STEP_SECONDS).ceil() as usize;
    let script = PathScript::new([run_step(heading, cap)]).with_config(*config);
    let (mut before, mut landed): (Option<Vec2>, bool) = (None, false);
    let played = replay_until(room, arrival, &script, |sample| {
        landed |= sample.grounded;
        let still = before.is_some_and(|p| (p - sample.position).length() < STILL);
        before = Some(sample.position);
        sample.tick > 0 && landed && (!sample.grounded || still)
    });
    let last = played.last();
    if landed && !last.grounded {
        last.tick.saturating_sub(1) + coyote
    } else {
        last.tick.min(cap)
    }
}

/// The family of one sweep: the runs, holds and variants it is the product of.
struct Plan {
    runs: Vec<(Heading, usize)>,
    holds: Vec<usize>,
    variants: Vec<Variant>,
    /// Ticks every script lasts.
    limit: usize,
    full_hold: usize,
    natural: usize,
    widen: usize,
}

/// The values of `h` and of `d` when every step is `widen` times its own.
fn axes(full_hold: usize, widen: usize) -> (Vec<usize>, Vec<usize>) {
    let mut holds: Vec<usize> = (1..=full_hold).step_by(HOLD_STEP * widen).collect();
    if holds.last() != Some(&full_hold) {
        holds.push(full_hold);
    }
    let delay_max = ABILITY_DELAY_MIN_RANGE.max(full_hold);
    let delays = (0..=delay_max)
        .step_by(ABILITY_DELAY_STEP * widen)
        .collect();
    (holds, delays)
}

impl Plan {
    fn new(
        room: &RoomLayout,
        arrival: Arrival,
        target: Target,
        loadout: &Loadout,
        config: &PlayerConfig,
    ) -> Self {
        let step = (config.move_speed * FIXED_STEP_SECONDS).max(1.0e-3);
        let across = (room.bounds.2 / step).ceil() as usize;
        let full_hold = full_jump_hold(config);
        let dash_held = loadout.abilities.contains(&Ability::Dash);
        let air_jump_held = loadout.abilities.contains(&Ability::DoubleJump);
        // The heading toward the target goes first, so a way is found early when there is one.
        let first = heading_toward(room, arrival, target);
        let other = if first == Heading::Right {
            Heading::Left
        } else {
            Heading::Right
        };
        let limits: Vec<(Heading, usize)> = [first, other]
            .into_iter()
            .map(|heading| (heading, run_limit(room, arrival, heading, config, across)))
            .collect();
        let count = |widen: usize| {
            let (holds, delays) = axes(full_hold, widen);
            let second = usize::from(dash_held) + usize::from(air_jump_held);
            let runs: usize = limits.iter().map(|(_, most)| most / widen + 1).sum();
            (1 + delays.len() * second) * holds.len() * runs
        };
        let natural = count(1);
        let mut widen = 1;
        while count(widen) > MAX_SCRIPTS && widen <= across {
            widen += 1;
        }
        let (holds, delays) = axes(full_hold, widen);
        let mut variants = vec![Variant::Plain];
        if dash_held {
            variants.extend(delays.iter().map(|&after| Variant::Dash { after }));
        }
        if air_jump_held {
            variants.extend(delays.iter().map(|&after| Variant::AirJump { after }));
        }
        let runs = limits
            .iter()
            .flat_map(|(heading, most)| (0..=*most).rev().step_by(widen).map(|a| (*heading, a)))
            .collect();
        Self {
            runs,
            holds,
            variants,
            limit: across + FLIGHT_ALLOWANCE,
            full_hold,
            natural,
            widen,
        }
    }

    fn len(&self) -> usize {
        self.variants.len() * self.runs.len() * self.holds.len()
    }

    fn member(&self, index: usize) -> Member {
        let per_variant = self.runs.len() * self.holds.len();
        let (heading, run) = self.runs[index % per_variant / self.holds.len()];
        Member {
            heading,
            run,
            hold: self.holds[index % self.holds.len()],
            variant: self.variants[index / per_variant],
        }
    }

    fn script(&self, member: Member, loadout: &Loadout, config: &PlayerConfig) -> PathScript {
        let side = member.heading;
        let mut steps = vec![run_step(side, member.run), jump(member.hold)];
        let mut used = member.run + 1;
        let mut press = |steps: &mut Vec<Step>, after: usize, key: Step| {
            steps.push(run_step(side, after));
            steps.push(key);
            used += after + 1;
        };
        match member.variant {
            Variant::Plain => {}
            Variant::Dash { after } => press(&mut steps, after, dash()),
            Variant::AirJump { after } => press(&mut steps, after, jump(self.full_hold)),
        }
        steps.push(run_step(side, self.limit.saturating_sub(used)));
        let mut script = PathScript::new(steps).with_config(*config);
        script.holds = loadout.clone();
        script
    }
}

/// The side of `arrival` the target lies on (right when it is level with it).
fn heading_toward(room: &RoomLayout, arrival: Arrival, target: Target) -> Heading {
    let from = match arrival {
        Arrival::Spawn => room.spawn.0,
        Arrival::At(point) => point.x,
    };
    let at = match target {
        Target::Exit(index) => room
            .exits
            .get(index)
            .map(|exit| exit.exit().zone(room.rect()).center().x),
        Target::Area(rect) => Some(rect.center().x),
    };
    match at {
        Some(x) if x < from => Heading::Left,
        _ => Heading::Right,
    }
}

/// The longest jump of a replay, the way `Reach` measures one: once the body has risen above where
/// it left the ground, the first time it is back at that height (or lands higher up), the distance
/// from its trailing edge at the takeoff to its leading edge now. It counts whether the body then
/// stands there or falls on into a pit, so it is the number to set beside `Reach::jump_distance`.
fn longest_jump(played: &Replay) -> f32 {
    const LEVEL: f32 = 0.01;
    let span = |from: Vec2, at: Vec2| (at.x - from.x).abs() + played.body.x;
    let mut best = 0.0_f32;
    let mut ground: Option<Vec2> = None;
    // The takeoff, and whether the body has risen above it since.
    let mut flight: Option<(Vec2, bool)> = None;
    for sample in &played.samples {
        if sample.grounded {
            if let Some((from, true)) = flight.take() {
                best = best.max(span(from, sample.position));
            }
            ground = Some(sample.position);
            continue;
        }
        if flight.is_none() {
            flight = ground.take().map(|from| (from, false));
        }
        if let Some((from, risen)) = flight {
            if sample.position.y < from.y - LEVEL {
                flight = Some((from, true));
            } else if risen {
                best = best.max(span(from, sample.position));
                flight = None;
            }
        }
    }
    best
}

/// Whether the body is at the target at this sample: an exit touched, or standing in the area.
fn at_target(room: &RoomLayout, target: Target, holds: &Loadout, body: Vec2, s: &Sample) -> bool {
    match target {
        Target::Exit(index) => room.exits.get(index).is_some_and(|exit| {
            let rect = Rect::new(
                s.position.x - body.x / 2.0,
                s.position.y - body.y / 2.0,
                body.x,
                body.y,
            );
            exit_touched(room, exit, rect, s.position, holds)
        }),
        Target::Area(rect) => s.grounded && rect.contains(s.position),
    }
}

/// The tick a replay got to the target at, judged as the path replay does for an exit (the first
/// touch, unless a hazard came first) and, for an area, by the body standing in it at any tick
/// (the script is not meant to end there, it runs on).
fn reached_at(
    room: &RoomLayout,
    target: Target,
    holds: &Loadout,
    played: &Replay,
) -> Option<usize> {
    match target {
        Target::Exit(_) => match played.verdict(room, target, holds) {
            Verdict::Reached { tick } => Some(tick),
            _ => None,
        },
        Target::Area(rect) => played
            .samples
            .iter()
            .take_while(|s| s.hazard.is_none())
            .find(|s| s.grounded && rect.contains(s.position))
            .map(|s| s.tick),
    }
}

/// Plays the family on `room` from `arrival` at `config`, holding `loadout`, until a script gets to
/// `target` or the family is spent.
pub fn sweep(
    room: &RoomLayout,
    arrival: Arrival,
    target: Target,
    loadout: &Loadout,
    config: &PlayerConfig,
) -> Sweep {
    let started = Instant::now();
    let plan = Plan::new(room, arrival, target, loadout, config);
    let mut result = Sweep {
        found: None,
        tried: 0,
        family: plan.len(),
        natural: plan.natural,
        widen: plan.widen,
        longest_jump: 0.0,
        elapsed: Duration::ZERO,
    };
    for index in 0..plan.len() {
        let member = plan.member(index);
        let script = plan.script(member, loadout, config);
        let mut before: Option<Vec2> = None;
        let played = replay_until(room, arrival, &script, |sample| {
            let still = before.is_some_and(|p| (p - sample.position).length() < STILL);
            before = Some(sample.position);
            at_target(room, target, loadout, config.size, sample)
                || (sample.tick > member.last_press() && sample.grounded && still)
        });
        result.tried += 1;
        result.longest_jump = result.longest_jump.max(longest_jump(&played));
        if let Some(tick) = reached_at(room, target, loadout, &played) {
            result.found = Some(Found {
                script,
                member,
                tick,
            });
            break;
        }
    }
    result.elapsed = started.elapsed();
    result
}

/// The first script of the family that reaches `target`, if there is one.
pub fn sweep_reaches(
    room: &RoomLayout,
    arrival: Arrival,
    target: Target,
    loadout: &Loadout,
    config: &PlayerConfig,
) -> Option<PathScript> {
    sweep(room, arrival, target, loadout, config)
        .found
        .map(|found| found.script)
}
