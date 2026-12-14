//! Crumbling platforms in play (`crate::crumble`, `docs/puzzles.md`): the player's move on each
//! tick, then the platforms' timers, and a fresh start whenever a room is entered. Nothing about
//! them is remembered by the run.
use super::GameState;
use crate::player::PlayerInput;

impl GameState {
    /// Moves the player for one tick, blocked by the terrain and by the pieces still standing
    /// (walls, barriers, crumbling platforms), then advances the crumbling platforms.
    pub(super) fn move_player(&mut self, input: PlayerInput, delta_seconds: f32) {
        let room = &mut self.rooms[self.current];
        let bounds = room.world_bounds();
        let collision = room.puzzles.collision(&room.terrain);
        self.player
            .update_with_terrain(input, delta_seconds, bounds, &collision);
        let (center, size) = (self.player.position(), self.player.size());
        room.puzzles.tick_crumbles(delta_seconds, center, size);
    }

    /// The player has just been put into the room being played: its platforms start whole.
    pub(super) fn reset_crumbles(&mut self) {
        self.rooms[self.current].puzzles.reset_crumbles();
    }
}

#[cfg(test)]
mod editor_tests;
#[cfg(test)]
mod tests;
