//! Macroquad drawing of what lies in a room to be taken: coins, shards, ability items, keys and
//! charms, each with a bob and a passing glint, and a burst where one was just taken. Only the
//! picture moves; what can be touched or picked up stays where the room puts it. A take is
//! noticed by what stopped lying here since the last frame, so the rules know nothing of this.

use hollow_steps::game::GameState;
use hollow_steps::item::{Item, ITEM_SIZE};
use hollow_steps::room::RoomId;
use hollow_steps::room_charms::CHARM_SIZE;
use hollow_steps::sprite::ART_PIXEL;
use macroquad::prelude::*;

use crate::sprite_draw::{snap, Sheet, Sprites};
use crate::ui_draw;

/// How far the picture bobs up and down, in world pixels, and how fast, in radians a second.
const BOB_HEIGHT: f32 = 3.0;
const BOB_SPEED: f32 = 3.0;
/// Seconds between two glints over one pickup.
const GLINT_EVERY: f32 = 2.2;
/// Where a glint sits from the pickup's centre.
const GLINT_AT: Vec2 = Vec2::new(6.0, -6.0);
const PROMPT_SIZE: f32 = 20.0;

const REWARD: Color = Color::new(1.0, 0.83, 0.36, 1.0);
const USABLE: Color = Color::new(1.0, 0.91, 0.69, 1.0);
const MAGIC: Color = Color::new(0.71, 0.55, 1.0, 1.0);

/// One thing lying in the room, as far as noticing its going needs.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Lying {
    at: Vec2,
    color: Color,
}

/// A burst still playing.
struct Burst {
    lying: Lying,
    since: f32,
}

#[derive(Default)]
pub struct Pickups {
    room: Option<RoomId>,
    lying: Vec<Lying>,
    bursts: Vec<Burst>,
}

/// What was in `before` and is not in `now`, one for each that went.
fn gone(before: &[Lying], now: &[Lying]) -> Vec<Lying> {
    let mut left = now.to_vec();
    before
        .iter()
        .filter(|was| match left.iter().position(|is| is == *was) {
            Some(index) => {
                left.swap_remove(index);
                false
            }
            None => true,
        })
        .copied()
        .collect()
}

/// The sheet animation of an item.
fn item_picture(item: Item) -> String {
    match item {
        Item::AmberShard => "shard".into(),
        Item::Dash => "dash".into(),
        Item::DoubleJump => "double_jump".into(),
        Item::WallJump => "wall_jump".into(),
        Item::Key(id) => format!("key{id}"),
    }
}

fn item_color(item: Item) -> Color {
    match item {
        Item::AmberShard => REWARD,
        Item::Dash | Item::DoubleJump | Item::WallJump | Item::Key(_) => USABLE,
    }
}

/// Seconds offset by place, so neighbors do not move in step.
fn phase(at: Vec2, clock: f32) -> f32 {
    clock + (at.x * 0.013 + at.y * 0.007).rem_euclid(GLINT_EVERY)
}

fn bobbed(at: Vec2, clock: f32) -> Vec2 {
    let lift = (phase(at, clock) * BOB_SPEED).sin() * BOB_HEIGHT;
    vec2(snap(at.x), snap(at.y + lift))
}

/// One frame of the animation `name` centred on `at`.
fn picture(sheet: &Sheet, name: &str, age: f32, at: Vec2, tint: Color) -> bool {
    let Some(clip) = sheet.meta.animations.get(name) else {
        return false;
    };
    sheet.centered(clip, clip.frame_at(age), at, 1.0, tint);
    true
}

fn glint(sprites: &Sprites, at: Vec2, age: f32) {
    let Some(sheet) = sprites.get("glint") else {
        return;
    };
    let Some(clip) = sheet.meta.animations.get("idle") else {
        return;
    };
    let age = age.rem_euclid(GLINT_EVERY);
    if age < clip.seconds() {
        sheet.centered(clip, clip.frame_at(age), at + GLINT_AT, 1.0, WHITE);
    }
}

/// Lights the picture up and names the pickup, for one the player can take now.
fn prompt(name: &str, top_left: Vec2) {
    ui_draw::text(
        format!("Up: pick up {name}"),
        top_left.x - 80.0,
        top_left.y - 40.0,
        PROMPT_SIZE,
        WHITE,
    );
}

/// Marks what can be used now: four corner marks just outside its rectangle.
pub fn reach_marks(at: Vec2, size: Vec2) {
    let half = size / 2.0 + vec2(6.0, 6.0);
    let arm = 3.0 * ART_PIXEL;
    for (dx, dy) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        let corner = vec2(snap(at.x + half.x * dx), snap(at.y + half.y * dy));
        let thick = ART_PIXEL;
        let x = corner.x - if dx > 0.0 { arm } else { 0.0 };
        let y = corner.y - if dy > 0.0 { arm } else { 0.0 };
        draw_rectangle(x, corner.y - thick / 2.0, arm, thick, WHITE);
        draw_rectangle(corner.x - thick / 2.0, y, thick, arm, WHITE);
    }
}

impl Pickups {
    /// Draws everything lying in the room and remembers it.
    pub fn draw(&mut self, game: &GameState, sprites: &Sprites, clock: f32) {
        let player = game.player();
        let mut now = Vec::new();
        for item in game.items() {
            let at = bobbed(item.position, clock);
            let color = item_color(item.item);
            now.push(Lying {
                at: item.position,
                color,
            });
            if let Some(sheet) = sprites.get("items") {
                picture(sheet, &item_picture(item.item), 0.0, at, WHITE);
            }
            glint(sprites, at, phase(item.position, clock));
            if item.can_pick_up(player) {
                reach_marks(item.position, ITEM_SIZE);
                prompt(item.item.name(), item.position - ITEM_SIZE / 2.0);
            }
        }
        for charm in game.room_charms() {
            let at = bobbed(charm.position, clock);
            now.push(Lying {
                at: charm.position,
                color: MAGIC,
            });
            if let Some(sheet) = sprites.get("charms") {
                if !picture(sheet, &charm.id, 0.0, at, WHITE) {
                    picture(sheet, "other", 0.0, at, WHITE);
                }
            }
            glint(sprites, at, phase(charm.position, clock));
            if charm.in_reach {
                reach_marks(charm.position, CHARM_SIZE);
                prompt(&charm.name, charm.position - CHARM_SIZE / 2.0);
            }
        }
        for coin in game.coins() {
            let at = bobbed(coin.position, clock);
            now.push(Lying {
                at: coin.position,
                color: REWARD,
            });
            if let Some(sheet) = sprites.get("coin") {
                picture(sheet, "idle", phase(coin.position, clock), at, WHITE);
            }
            glint(sprites, at, phase(coin.position, clock));
        }
        self.remember(game.room().id, now, clock);
    }

    /// Starts a burst for what went since the last frame in the same room.
    fn remember(&mut self, room: RoomId, now: Vec<Lying>, clock: f32) {
        if self.room == Some(room) {
            let taken = gone(&self.lying, &now);
            self.bursts.extend(taken.into_iter().map(|lying| Burst {
                lying,
                since: clock,
            }));
        } else {
            self.bursts.clear();
        }
        self.room = Some(room);
        self.lying = now;
    }

    /// The bursts, drawn last so they show over the player.
    pub fn draw_bursts(&mut self, sprites: &Sprites, clock: f32) {
        let Some(sheet) = sprites.get("burst") else {
            return;
        };
        let Some(clip) = sheet.meta.animations.get("idle") else {
            return;
        };
        self.bursts
            .retain(|burst| clock >= burst.since && clock - burst.since < clip.seconds());
        for burst in &self.bursts {
            let frame = clip.frame_at(clock - burst.since);
            sheet.centered(clip, frame, burst.lying.at, 1.0, burst.lying.color);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lying(x: f32) -> Lying {
        Lying {
            at: vec2(x, 0.0),
            color: REWARD,
        }
    }

    #[test]
    fn only_what_stopped_lying_here_bursts_once_each() {
        let before = [lying(1.0), lying(2.0), lying(2.0)];
        assert_eq!(gone(&before, &before), []);
        assert_eq!(gone(&before, &[lying(2.0), lying(1.0)]), [lying(2.0)]);
        assert_eq!(gone(&[], &before), [], "something new is not a take");
    }

    #[test]
    fn a_new_room_bursts_nothing() {
        let mut pickups = Pickups::default();
        pickups.remember(RoomId::First, vec![lying(1.0)], 0.0);
        pickups.remember(RoomId::Second, Vec::new(), 1.0);
        assert!(pickups.bursts.is_empty());
        pickups.remember(RoomId::Second, vec![lying(1.0)], 2.0);
        pickups.remember(RoomId::Second, Vec::new(), 3.0);
        assert_eq!(pickups.bursts.len(), 1);
    }
}
