//! The crumbling-platform controls of the Room tools panel: add one (`editor_crumble`) and edit
//! the selected one's size and times. It is moved by dragging it on the canvas, like a hazard.
use std::ops::RangeInclusive;

use super::platform_fields::{add_button, draw, Row, Section, SIZE};
use super::widgets::panel_label;
use super::{EditorSession, EditorUi};
use egui_macroquad::egui;
use hollow_steps::crumble::{
    MAX_DELAY_SECONDS, MAX_RESPAWN_SECONDS, MIN_DELAY_SECONDS, MIN_RESPAWN_SECONDS,
};
use hollow_steps::editor::{RoomDraft, Selection};
use hollow_steps::editor_crumble::CrumbleFields;

const DELAY: RangeInclusive<f32> = MIN_DELAY_SECONDS..=MAX_DELAY_SECONDS;
const RESPAWN: RangeInclusive<f32> = MIN_RESPAWN_SECONDS..=MAX_RESPAWN_SECONDS;

/// The button and, for a selected platform, its fields.
pub(super) fn draw_crumble_controls(
    ui: &mut egui::Ui,
    editor: &mut EditorSession,
    state: &mut EditorUi,
) {
    add_button(
        ui,
        editor,
        state,
        "Add crumbling platform",
        RoomDraft::add_crumble,
    );
    let Some(Selection::Crumble(index)) = state.selected else {
        return;
    };
    if let Some(current) = editor.draft.crumble_fields(index) {
        let section = Section {
            title: "Crumbling platform",
            id: ("crumble fields", "crumble field"),
            footer: "Stand on it and it goes, then comes back.",
            rows,
            set: RoomDraft::set_crumble_fields,
        };
        draw(ui, editor, state, index, current, section);
    }
}

fn rows(fields: &mut CrumbleFields) -> [Row<'_>; 4] {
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
            label: "Falls after",
            value: &mut fields.delay_seconds,
            range: DELAY,
            unit: " s",
        },
        Row {
            label: "Back after",
            value: &mut fields.respawn_seconds,
            range: RESPAWN,
            unit: " s",
        },
    ]
}

/// The legend line for the marker, once the room has a platform (see `puzzle_panel`).
pub(super) fn draw_legend(ui: &mut egui::Ui, editor: &EditorSession) {
    if !editor.draft.layout.crumbles.is_empty() {
        panel_label(ui, "Sand: crumbling platform (falls after / back after)");
    }
}

#[cfg(test)]
mod tests;
