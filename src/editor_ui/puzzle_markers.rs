//! The canvas markers of the room's puzzle pieces (breakable walls, switches and barriers) and
//! of its crumbling and moving platforms. Their
//! colors differ from the hazards' magenta and from every other marker's; the panel's legend
//! (`puzzle_panel::draw_legend`) names them.
use hollow_steps::editor::{EditorSession, Selection};
use macroquad::prelude::*;

/// Brown, like the stone of a wall.
const BREAKABLE: Color = Color::new(0.72, 0.50, 0.28, 1.0);
/// Teal, a plate to strike.
const SWITCH: Color = Color::new(0.10, 0.75, 0.72, 1.0);
/// Slate, iron bars.
const BARRIER: Color = Color::new(0.55, 0.62, 0.78, 1.0);
/// Sand, stone that will not hold.
const CRUMBLE: Color = Color::new(0.87, 0.80, 0.62, 1.0);
/// Lime, a platform that moves.
pub(crate) const MOVER: Color = Color::new(0.66, 0.90, 0.20, 1.0);

/// One marker for each wall, switch, barrier, crumbling and moving platform of the draft, over
/// the piece's own rectangle (a moving platform's at the start of its path).
pub(crate) fn markers(editor: &EditorSession) -> Vec<(Selection, Rect, Color)> {
    let layout = &editor.draft.layout;
    let walls = layout
        .breakables
        .iter()
        .enumerate()
        .map(|(i, wall)| (Selection::Breakable(i), wall.rect(), BREAKABLE));
    let switches = layout
        .switches
        .iter()
        .enumerate()
        .map(|(i, switch)| (Selection::Switch(i), switch.rect(), SWITCH));
    let barriers = layout
        .barriers
        .iter()
        .enumerate()
        .map(|(i, barrier)| (Selection::Barrier(i), barrier.rect(), BARRIER));
    let crumbles = layout
        .crumbles
        .iter()
        .enumerate()
        .map(|(i, crumble)| (Selection::Crumble(i), crumble.rect(), CRUMBLE));
    let movers = layout
        .movers
        .iter()
        .enumerate()
        .map(|(i, mover)| (Selection::Mover(i), mover.rect(), MOVER));
    walls
        .chain(switches)
        .chain(barriers)
        .chain(crumbles)
        .chain(movers)
        .collect()
}
