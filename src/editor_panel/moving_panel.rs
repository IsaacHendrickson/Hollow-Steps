//! The moving-platform controls of the Room tools panel: add one (`editor_moving`) and edit the
//! selected one's size, speed and pause. It and the far end of its path are dragged on the canvas.
use std::ops::RangeInclusive;

use super::platform_fields::{add_button, draw, Row, Section, SIZE};
use super::widgets::panel_label;
use super::{EditorSession, EditorUi};
use egui_macroquad::egui;
use hollow_steps::editor::{RoomDraft, Selection};
use hollow_steps::editor_moving::MoverFields;
use hollow_steps::moving::{MAX_PAUSE_SECONDS, MAX_SPEED, MIN_SPEED};

const SPEED: RangeInclusive<f32> = MIN_SPEED..=MAX_SPEED;
const PAUSE: RangeInclusive<f32> = 0.0..=MAX_PAUSE_SECONDS;

/// The button and, for a selected platform, its fields.
pub(super) fn draw_moving_controls(
    ui: &mut egui::Ui,
    editor: &mut EditorSession,
    state: &mut EditorUi,
) {
    add_button(
        ui,
        editor,
        state,
        "Add moving platform",
        RoomDraft::add_mover,
    );
    let Some(Selection::Mover(index)) = state.selected else {
        return;
    };
    if let Some(current) = editor.draft.mover_fields(index) {
        let section = Section {
            title: "Moving platform",
            id: ("mover fields", "mover field"),
            footer: "Drag the square at the far end of its path.",
            rows,
            set: RoomDraft::set_mover_fields,
        };
        draw(ui, editor, state, index, current, section);
    }
}

fn rows(fields: &mut MoverFields) -> [Row<'_>; 4] {
    [
        Row {
            label: "Platform width",
            value: &mut fields.width,
            range: SIZE,
            unit: " px",
        },
        Row {
            label: "Platform height",
            value: &mut fields.height,
            range: SIZE,
            unit: " px",
        },
        Row {
            label: "Speed",
            value: &mut fields.speed,
            range: SPEED,
            unit: " px/s",
        },
        Row {
            label: "Pause at ends",
            value: &mut fields.pause_seconds,
            range: PAUSE,
            unit: " s",
        },
    ]
}

/// The legend line for the marker, once the room has a platform (see `puzzle_panel`).
pub(super) fn draw_legend(ui: &mut egui::Ui, editor: &EditorSession) {
    if !editor.draft.layout.movers.is_empty() {
        panel_label(ui, "Lime: moving platform and its path (speed)");
    }
}

#[cfg(test)]
mod tests;
