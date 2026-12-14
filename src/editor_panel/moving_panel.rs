//! The moving-platform controls of the Room tools panel: add one (`editor_moving`) and edit the
//! selected one's size, speed and pause. It and the far end of its path are dragged on the canvas.
use std::ops::RangeInclusive;

use super::widgets::{panel_button, panel_label, probe, section};
use super::{EditorSession, EditorUi};
use egui_macroquad::egui;
use hollow_steps::editor::{RoomDraft, Selection};
use hollow_steps::editor_history::{tracked, History};
use hollow_steps::editor_moving::MoverFields;
use hollow_steps::editor_tools::EditorTool;
use hollow_steps::moving::{MAX_PAUSE_SECONDS, MAX_SPEED, MIN_SPEED};
use hollow_steps::puzzle::MIN_PIECE_SIZE;

/// The widest or tallest a platform can be set to in the panel; the room still has to fit it.
const MAX_SIDE: f32 = 2000.0;
const SIZE: RangeInclusive<f32> = MIN_PIECE_SIZE..=MAX_SIDE;
const SPEED: RangeInclusive<f32> = MIN_SPEED..=MAX_SPEED;
const PAUSE: RangeInclusive<f32> = 0.0..=MAX_PAUSE_SECONDS;

/// The button and, for a selected platform, its fields.
pub(super) fn draw_moving_controls(
    ui: &mut egui::Ui,
    editor: &mut EditorSession,
    state: &mut EditorUi,
) {
    if panel_button(ui, "Add moving platform") {
        match tracked(&mut state.history, editor, |e| {
            RoomDraft::add_mover(&mut e.draft)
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
    if let Some(Selection::Mover(index)) = state.selected {
        draw_fields(ui, editor, state, index);
    }
}

/// The legend line for the marker, once the room has a platform (see `puzzle_panel`).
pub(super) fn draw_legend(ui: &mut egui::Ui, editor: &EditorSession) {
    if !editor.draft.layout.movers.is_empty() {
        panel_label(ui, "Lime: moving platform and its path (speed)");
    }
}

/// Size, speed and pause of the selected platform. A whole drag is one undo step.
fn draw_fields(ui: &mut egui::Ui, editor: &mut EditorSession, state: &mut EditorUi, index: usize) {
    let Some(current) = editor.draft.mover_fields(index) else {
        return;
    };
    section(ui, "Moving platform", |ui| {
        let mut edited = current;
        let rows = egui::Grid::new("mover fields")
            .num_columns(2)
            .show(ui, |ui| {
                [
                    row(ui, "Platform width", &mut edited.width, SIZE, " px"),
                    row(ui, "Platform height", &mut edited.height, SIZE, " px"),
                    row(ui, "Speed", &mut edited.speed, SPEED, " px/s"),
                    row(ui, "Pause at ends", &mut edited.pause_seconds, PAUSE, " s"),
                ]
            });
        if rows.inner.iter().any(|row| row.drag_started()) {
            state.history.begin_gesture(&editor.draft);
        }
        apply_fields(editor, &mut state.history, index, current, edited);
        if rows.inner.iter().any(|row| row.drag_stopped()) {
            state.history.end_gesture(&editor.draft);
        }
        panel_label(ui, "Drag the square at the far end of its path.");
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
        (egui::Id::new(("mover field", label)), response.rect)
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
    current: MoverFields,
    edited: MoverFields,
) {
    if edited == current {
        return;
    }
    let change = |e: &mut EditorSession| e.draft.set_mover_fields(index, edited);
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
