//! The crumbling-platform controls of the Room tools panel: add one (`editor_crumble`) and edit
//! the selected one's size and times. It is moved by dragging it on the canvas, like a hazard.
use std::ops::RangeInclusive;

use super::widgets::{panel_button, panel_label, probe, section};
use super::{EditorSession, EditorUi};
use egui_macroquad::egui;
use hollow_steps::crumble::{
    MAX_DELAY_SECONDS, MAX_RESPAWN_SECONDS, MIN_DELAY_SECONDS, MIN_RESPAWN_SECONDS,
};
use hollow_steps::editor::{RoomDraft, Selection};
use hollow_steps::editor_crumble::CrumbleFields;
use hollow_steps::editor_history::{tracked, History};
use hollow_steps::editor_tools::EditorTool;
use hollow_steps::puzzle::MIN_PIECE_SIZE;

/// The widest or tallest a platform can be set to in the panel; the room still has to fit it.
const MAX_SIDE: f32 = 2000.0;
const SIZE: RangeInclusive<f32> = MIN_PIECE_SIZE..=MAX_SIDE;
const DELAY: RangeInclusive<f32> = MIN_DELAY_SECONDS..=MAX_DELAY_SECONDS;
const RESPAWN: RangeInclusive<f32> = MIN_RESPAWN_SECONDS..=MAX_RESPAWN_SECONDS;

/// The button and, for a selected platform, its fields.
pub(super) fn draw_crumble_controls(
    ui: &mut egui::Ui,
    editor: &mut EditorSession,
    state: &mut EditorUi,
) {
    if panel_button(ui, "Add crumbling platform") {
        match tracked(&mut state.history, editor, |e| {
            RoomDraft::add_crumble(&mut e.draft)
        }) {
            Ok(selection) => {
                state.selected = Some(selection);
                editor.dirty = true;
                editor.message.clear();
                state.tool = EditorTool::Select;
                state.destination = None;
            }
            Err(error) => editor.message = error,
        }
    }
    if let Some(Selection::Crumble(index)) = state.selected {
        draw_fields(ui, editor, state, index);
    }
}

/// The legend line for the marker, once the room has a platform (see `puzzle_panel`).
pub(super) fn draw_legend(ui: &mut egui::Ui, editor: &EditorSession) {
    if !editor.draft.layout.crumbles.is_empty() {
        panel_label(ui, "Sand: crumbling platform (falls after / back after)");
    }
}

/// Size and times of the selected platform. A whole drag is one undo step, like the other pieces.
fn draw_fields(ui: &mut egui::Ui, editor: &mut EditorSession, state: &mut EditorUi, index: usize) {
    let Some(current) = editor.draft.crumble_fields(index) else {
        return;
    };
    section(ui, "Crumbling platform", |ui| {
        let mut edited = current;
        let rows = egui::Grid::new("crumble fields")
            .num_columns(2)
            .show(ui, |ui| {
                [
                    row(ui, "Platform width", &mut edited.width, SIZE, " px"),
                    row(ui, "Platform height", &mut edited.height, SIZE, " px"),
                    row(ui, "Falls after", &mut edited.delay_seconds, DELAY, " s"),
                    row(ui, "Back after", &mut edited.respawn_seconds, RESPAWN, " s"),
                ]
            });
        if rows.inner.iter().any(|row| row.drag_started()) {
            state.history.begin_gesture(&editor.draft);
        }
        apply_fields(editor, &mut state.history, index, current, edited);
        if rows.inner.iter().any(|row| row.drag_stopped()) {
            state.history.end_gesture(&editor.draft);
        }
        panel_label(ui, "Stand on it and it goes, then comes back.");
    });
}

fn row(
    ui: &mut egui::Ui,
    label: &str,
    value: &mut f32,
    range: RangeInclusive<f32>,
    unit: &str,
) -> egui::Response {
    panel_label(ui, label);
    let seconds = unit == " s";
    let response = ui.add(
        egui::DragValue::new(value)
            .range(range)
            .speed(if seconds { 0.05 } else { 1.0 })
            .fixed_decimals(usize::from(seconds))
            .suffix(unit),
    );
    probe(ui, || {
        (egui::Id::new(("crumble field", label)), response.rect)
    });
    ui.end_row();
    response
}

/// Applies an edit made this frame, the same way as `puzzle_panel`: a refused value leaves the
/// draft as it was and says why.
fn apply_fields(
    editor: &mut EditorSession,
    history: &mut History,
    index: usize,
    current: CrumbleFields,
    edited: CrumbleFields,
) {
    if edited == current {
        return;
    }
    let change = |e: &mut EditorSession| e.draft.set_crumble_fields(index, edited);
    let result = if history.gesture_open() {
        change(editor)
    } else {
        tracked(history, editor, change)
    };
    match result {
        Ok(()) => {
            editor.dirty = true;
            editor.message.clear();
        }
        Err(error) => editor.message = error,
    }
}

#[cfg(test)]
mod tests;
