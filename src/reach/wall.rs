//! The wall kick's part of the reach: how high one kick rises and how far it carries, measured on
//! the real `Player` by kicking off a wall high above the test world, jump held and steering away.
//!
//! The distance is a gap, counted like `Reach::jump_distance`: from the wall to the body's leading
//! edge, the last tick it is still above the height it kicked from. So it is also the widest shaft
//! a chain of kicks climbs: a wall that near is reached above the last kick, and every kick gains
//! height. A farther one is reached below it. Nothing is searched.
use macroquad::math::{Rect, Vec2};

use super::{Keys, World, MAX_TICKS, TOP};
use crate::item::Item;
use crate::player::{Player, PlayerConfig, PlayerInput};
use crate::timestep::FIXED_STEP_SECONDS;

/// The face of the wall the kick leaves from, well left of the takeoff platform's end.
const FACE: f32 = -300.0;
/// How far above the platforms the kick starts, so the flight never lands on them.
const LAUNCH_ABOVE: f32 = 2_000.0;

/// One kick, in pixels.
pub(super) struct Kick {
    /// How far it lifts the body above where it kicked.
    pub height: f32,
    /// From the wall to the leading edge, the last tick above where it kicked; 0 when it never
    /// rises, or never comes back down in the flight budget.
    pub distance: f32,
}

pub(super) fn kick(config: &PlayerConfig) -> Kick {
    let wall = Rect::new(FACE - 40.0, TOP - 20_000.0, 40.0, 20_000.0);
    let world = World::new(None, &[wall]);
    let mut player = Player::new(Vec2::ZERO, *config);
    player.collect_item(Item::WallJump);
    player.place_at(
        Vec2::new(FACE + config.size.x / 2.0, TOP - LAUNCH_ABOVE),
        world.bounds,
    );
    let start = player.position();
    let (mut highest, mut farthest) = (start.y, start.x);
    let mut came_down = false;
    let mut keys = Keys::TAKEOFF;
    for _ in 0..MAX_TICKS {
        let input = PlayerInput {
            move_axis: keys.axis,
            jump_pressed: keys.jump,
            jump_held: keys.hold,
            ..PlayerInput::default()
        };
        player.update_with_terrain(input, FIXED_STEP_SECONDS, world.bounds, &world.terrain);
        player.take_events();
        let at = player.position();
        if at.y >= start.y {
            came_down = true;
            break;
        }
        highest = highest.min(at.y);
        farthest = farthest.max(at.x);
        keys = Keys::FLY;
    }
    let rose = highest < start.y;
    Kick {
        height: start.y - highest,
        distance: if rose && came_down {
            farthest + config.size.x / 2.0 - FACE
        } else {
            0.0
        },
    }
}
