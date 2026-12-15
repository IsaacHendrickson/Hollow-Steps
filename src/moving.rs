//! Moving platforms: solid rectangles that go back and forth along a straight path and carry
//! the player who stands on them. Here: how a room file stores them (`MovingPlatformPlacement`,
//! in `RoomLayout::movers`), how the layout checks them, and the live platforms of a room being
//! played (`RoomMovers`, held by `puzzle::RoomPuzzles` so they collide the way the other pieces
//! do). The rule is in `docs/puzzles.md`.
//!
//! A platform's position comes from a clock that advances by the `delta_seconds` given, so it is
//! deterministic on the fixed step. The clock is never written to the layout.
use macroquad::math::{Rect, Vec2};
use serde::{Deserialize, Serialize};

use crate::editor::RoomLayout;
use crate::player::{Player, WorldBounds};
use crate::puzzle::{check_rect, overlaps};
use crate::terrain::{rests_on, Limits, Terrain};
use crate::timestep::FIXED_STEP_SECONDS;

/// The slowest and fastest a platform can go, in pixels per second.
pub const MIN_SPEED: f32 = 20.0;
pub const MAX_SPEED: f32 = 300.0;
/// The longest pause at each end of the path, in seconds.
pub const MAX_PAUSE_SECONDS: f32 = 3.0;
/// A shorter path than this is refused.
pub const MIN_PATH_LENGTH: f32 = 16.0;
/// The most time one tick moves a platform on, however large `delta_seconds` is.
pub const MAX_TICK_SECONDS: f32 = 0.25;

/// Rounding allowed when a pushed or carried player is checked against the room's edges.
const EDGE_EPSILON: f32 = 0.001;
/// The player's body, which the room's spawn must keep clear of.
const PLAYER_BODY: Vec2 = Vec2::new(32.0, 48.0);

/// One moving platform in a room file.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct MovingPlatformPlacement {
    /// `(x, y, width, height)` where it starts, like a solid.
    pub rect: (f32, f32, f32, f32),
    /// Where its top-left corner is at the far end of its path.
    pub to: (f32, f32),
    /// Pixels per second, `MIN_SPEED` to `MAX_SPEED`.
    pub speed: f32,
    /// Seconds it waits at each end.
    pub pause_seconds: f32,
}

impl MovingPlatformPlacement {
    /// The rectangle at the start of the path.
    pub fn rect(&self) -> Rect {
        let (x, y, w, h) = self.rect;
        Rect::new(x, y, w, h)
    }

    /// The rectangle at the far end of the path.
    pub fn far_rect(&self) -> Rect {
        Rect::new(self.to.0, self.to.1, self.rect.2, self.rect.3)
    }

    pub fn path_length(&self) -> f32 {
        Vec2::from(self.to).distance(Vec2::new(self.rect.0, self.rect.1))
    }

    /// Whether the platform, anywhere along its path, shares more than an edge with `other`.
    pub fn sweeps_over(&self, other: Rect) -> bool {
        // The top-left corner overlaps `other` exactly when it is inside `other` grown by the
        // platform's size up and to the left, so this is a segment against a box.
        let (x, y, w, h) = self.rect;
        let from = [x, y];
        let step = [self.to.0 - x, self.to.1 - y];
        let low = [other.x - w + EDGE_EPSILON, other.y - h + EDGE_EPSILON];
        let high = [other.right() - EDGE_EPSILON, other.bottom() - EDGE_EPSILON];
        let (mut enter, mut leave) = (f32::NEG_INFINITY, f32::INFINITY);
        for axis in 0..2 {
            if step[axis] == 0.0 {
                if from[axis] <= low[axis] || from[axis] >= high[axis] {
                    return false;
                }
                continue;
            }
            let a = (low[axis] - from[axis]) / step[axis];
            let b = (high[axis] - from[axis]) / step[axis];
            enter = enter.max(a.min(b));
            leave = leave.min(a.max(b));
        }
        enter < leave && enter < 1.0 && leave > 0.0
    }
}

/// A moving platform of the room being played.
#[derive(Clone, Debug, PartialEq)]
pub struct Mover {
    placement: MovingPlatformPlacement,
    /// Seconds into its cycle: out, wait, back, wait.
    clock: f64,
}

impl Mover {
    fn new(placement: MovingPlatformPlacement) -> Self {
        Self {
            placement,
            clock: 0.0,
        }
    }

    pub fn placement(&self) -> &MovingPlatformPlacement {
        &self.placement
    }

    /// Where it is now.
    pub fn rect(&self) -> Rect {
        self.rect_at(self.clock)
    }

    fn travel_seconds(&self) -> f64 {
        f64::from(self.placement.path_length()) / f64::from(self.placement.speed)
    }

    fn cycle_seconds(&self) -> f64 {
        2.0 * (self.travel_seconds() + f64::from(self.placement.pause_seconds))
    }

    /// How far along the path it is at `clock`, 0 at the start and 1 at the far end.
    fn along(&self, clock: f64) -> f32 {
        let travel = self.travel_seconds();
        let pause = f64::from(self.placement.pause_seconds);
        let along = if clock < travel {
            clock / travel
        } else if clock < travel + pause {
            1.0
        } else {
            1.0 - (clock - travel - pause) / travel
        };
        along.clamp(0.0, 1.0) as f32
    }

    fn rect_at(&self, clock: f64) -> Rect {
        let start = self.placement.rect();
        let at = start
            .point()
            .lerp(self.placement.to.into(), self.along(clock));
        Rect::new(at.x, at.y, start.w, start.h)
    }
}

/// The moving platforms of the room being played, in file order.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RoomMovers {
    pieces: Vec<Mover>,
}

impl RoomMovers {
    /// Every platform at the start of its path.
    pub fn from_placements(placements: &[MovingPlatformPlacement]) -> Self {
        Self {
            pieces: placements.iter().cloned().map(Mover::new).collect(),
        }
    }

    /// What the file said, wherever the platforms are now.
    pub fn placements(&self) -> Vec<MovingPlatformPlacement> {
        self.pieces
            .iter()
            .map(|piece| piece.placement.clone())
            .collect()
    }

    pub fn pieces(&self) -> &[Mover] {
        &self.pieces
    }

    /// Where every platform is now.
    pub fn standing(&self) -> impl Iterator<Item = Rect> + '_ {
        self.pieces.iter().map(Mover::rect)
    }

    /// Every platform back at the start of its path (the room is entered).
    pub fn reset(&mut self) {
        for piece in &mut self.pieces {
            piece.clock = 0.0;
        }
    }

    /// One tick, before the player's own move: each platform goes on along its path, carrying
    /// the player who stands on it and pushing one that is in its way. `solids` are the other
    /// things the player collides with. A platform that would have to push the player into one
    /// of them, or out of the room, holds still for the tick.
    ///
    /// A delta that is not finite or below 0 counts as 0, and at most `MAX_TICK_SECONDS` is
    /// played, in steps no longer than the fixed step.
    pub fn tick(
        &mut self,
        delta_seconds: f32,
        player: &mut Player,
        solids: &[Rect],
        bounds: WorldBounds,
    ) {
        if self.pieces.is_empty() || !delta_seconds.is_finite() || delta_seconds <= 0.0 {
            return;
        }
        let delta_seconds = delta_seconds.min(MAX_TICK_SECONDS);
        let steps = (delta_seconds / FIXED_STEP_SECONDS - 0.001).ceil().max(1.0);
        let step = f64::from(delta_seconds / steps);
        for _ in 0..steps as u32 {
            self.step(step, player, solids, bounds);
        }
    }

    /// The platform the player rides: the first in the file under their feet. A player who
    /// also stands on one of `solids` rides it only with their middle over it, so a toe on a
    /// platform does not drag them off a ledge.
    fn ridden(&self, player: &Player, solids: &[Rect]) -> Option<usize> {
        if player.velocity().y < 0.0 {
            return None;
        }
        let at = player.position();
        let body = body_at(at, player.size());
        let on_fixed = solids.iter().any(|solid| rests_on(&body, solid));
        self.pieces.iter().position(|piece| {
            let top = piece.rect();
            rests_on(&body, &top) && (!on_fixed || (top.x..=top.right()).contains(&at.x))
        })
    }

    fn step(&mut self, seconds: f64, player: &mut Player, solids: &[Rect], bounds: WorldBounds) {
        let size = player.size();
        // Who rides what is settled before anything moves.
        let rider = self.ridden(player, solids);
        for index in 0..self.pieces.len() {
            let piece = &self.pieces[index];
            let clock = (piece.clock + seconds).rem_euclid(piece.cycle_seconds());
            let (from, to) = (piece.rect(), piece.rect_at(clock));
            let moved = to.point() - from.point();
            if moved == Vec2::ZERO {
                self.pieces[index].clock = clock;
                continue;
            }
            let mut others = solids.to_vec();
            others.extend(
                self.pieces
                    .iter()
                    .enumerate()
                    .filter(|&(other, _)| other != index)
                    .map(|(_, piece)| piece.rect()),
            );
            let others = Terrain::new(others);
            let mut center = player.position();
            if rider == Some(index) {
                center = carried(center, size, moved, to, &others, bounds);
            }
            if overlaps(to, body_at(center, size)) {
                match pushed(center, size, moved, from, to, &others, bounds) {
                    Some(free) => center = free,
                    // Never crush: the platform waits, and its clock with it.
                    None => continue,
                }
            }
            player.moved_by_platform(center);
            self.pieces[index].clock = clock;
        }
    }
}

/// Where a rider of a platform that moved by `moved` to `to` ends up: as far along with it as
/// the other solids and the room let them.
fn carried(
    mut center: Vec2,
    size: Vec2,
    moved: Vec2,
    to: Rect,
    others: &Terrain,
    bounds: WorldBounds,
) -> Vec2 {
    let limits = Limits {
        left: bounds.left,
        right: bounds.right,
        floor_y: bounds.floor_y,
    };
    let contacts = others.move_body_below(&mut center, size, moved, limits, bounds.top);
    if !contacts.floor && !contacts.ceiling {
        // Exactly on top, so rounding never leaves the feet above or inside the platform.
        center.y = to.y - size.y / 2.0;
    }
    center
}

/// The player moved out of a platform that went `from` here `to` there, along its motion: past
/// the face it leads with, on an axis where the player was ahead of that face. `None` when
/// every such place is inside a solid or outside the room.
fn pushed(
    center: Vec2,
    size: Vec2,
    moved: Vec2,
    from: Rect,
    to: Rect,
    others: &Terrain,
    bounds: WorldBounds,
) -> Option<Vec2> {
    let body = body_at(center, size);
    let along_x = (moved.x != 0.0).then(|| {
        let (ahead, x) = if moved.x > 0.0 {
            let ahead = body.x >= from.right() - EDGE_EPSILON;
            (ahead, to.right() + size.x / 2.0)
        } else {
            let ahead = body.right() <= from.x + EDGE_EPSILON;
            (ahead, to.x - size.x / 2.0)
        };
        (ahead, Vec2::new(x, center.y))
    });
    let along_y = (moved.y != 0.0).then(|| {
        let (ahead, y) = if moved.y > 0.0 {
            let ahead = body.y >= from.bottom() - EDGE_EPSILON;
            (ahead, to.bottom() + size.y / 2.0)
        } else {
            let ahead = body.bottom() <= from.y + EDGE_EPSILON;
            (ahead, to.y - size.y / 2.0)
        };
        (ahead, Vec2::new(center.x, y))
    });
    let mut ways: Vec<(bool, Vec2)> = along_x.into_iter().chain(along_y).collect();
    // A player already inside it (ahead on no axis) takes the shortest way along its motion.
    if ways.iter().any(|way| way.0) {
        ways.retain(|way| way.0);
    }
    ways.sort_by(|a, b| center.distance(a.1).total_cmp(&center.distance(b.1)));
    ways.into_iter()
        .map(|way| way.1)
        .find(|&place| is_free(place, size, others, bounds))
}

fn is_free(center: Vec2, size: Vec2, others: &Terrain, bounds: WorldBounds) -> bool {
    let body = body_at(center, size);
    body.x >= bounds.left - EDGE_EPSILON
        && body.right() <= bounds.right + EDGE_EPSILON
        && body.y >= bounds.top - EDGE_EPSILON
        && body.bottom() <= bounds.floor_y + EDGE_EPSILON
        && !others.overlaps_body(center, size)
}

fn body_at(center: Vec2, size: Vec2) -> Rect {
    Rect::new(
        center.x - size.x / 2.0,
        center.y - size.y / 2.0,
        size.x,
        size.y,
    )
}

impl RoomLayout {
    /// Every moving platform has valid numbers, and nothing it passes over on its whole path is
    /// outside the room, the spawn or solid: the floor, the terrain, a breakable wall, a barrier
    /// or a crumbling platform. Moving platforms may cross each other. Other rooms' arrivals are
    /// checked by `validate_arrival`.
    pub(crate) fn validate_movers(&self) -> Result<(), String> {
        const LABEL: &str = "moving platform";
        let room = self.rect();
        let spawn = body_at(self.spawn.into(), PLAYER_BODY);
        let floor = Rect::new(
            room.x,
            self.floor_y,
            room.w,
            (room.bottom() - self.floor_y).max(0.0),
        );
        for (index, mover) in self.movers.iter().enumerate() {
            check_rect(LABEL, index, mover.rect, room)?;
            let (_, _, w, h) = mover.rect;
            let (to_x, to_y) = mover.to;
            if !(to_x.is_finite() && to_y.is_finite()) {
                return Err(format!("{LABEL} {index} must have finite numbers"));
            }
            if !(MIN_SPEED..=MAX_SPEED).contains(&mover.speed) {
                return Err(format!(
                    "{LABEL} {index} speed must be between {MIN_SPEED} and {MAX_SPEED}"
                ));
            }
            if !(0.0..=MAX_PAUSE_SECONDS).contains(&mover.pause_seconds) {
                return Err(format!(
                    "{LABEL} {index} pause must be between 0 and {MAX_PAUSE_SECONDS} seconds"
                ));
            }
            // Both ends inside is the whole straight path inside.
            if to_x < room.x || to_y < room.y || to_x + w > room.right() || to_y + h > room.bottom()
            {
                return Err(format!(
                    "{LABEL} {index} path must stay inside the room bounds"
                ));
            }
            if mover.path_length() < MIN_PATH_LENGTH {
                return Err(format!(
                    "{LABEL} {index} path must be at least {MIN_PATH_LENGTH} px long"
                ));
            }
            if mover.sweeps_over(spawn) {
                return Err(format!("spawn must not be in the path of {LABEL} {index}"));
            }
            if mover.sweeps_over(floor) {
                return Err(format!("{LABEL} {index} must not pass into the floor"));
            }
            let terrain = self
                .terrain
                .iter()
                .map(|&(x, y, w, h)| ("terrain", Rect::new(x, y, w, h)));
            let walls = self
                .breakables
                .iter()
                .map(|wall| ("a breakable wall", wall.rect()));
            let barriers = self.barriers.iter().map(|bars| ("a barrier", bars.rect()));
            let crumbles = self
                .crumbles
                .iter()
                .map(|piece| ("a crumbling platform", piece.rect()));
            let mut solids = terrain.chain(walls).chain(barriers).chain(crumbles);
            if let Some((what, _)) = solids.find(|(_, solid)| mover.sweeps_over(*solid)) {
                return Err(format!("{LABEL} {index} must not pass into {what}"));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
