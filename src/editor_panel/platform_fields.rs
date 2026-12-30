//! What the two platform panels (`crumble_panel`, `moving_panel`) do the same way: the Add
//! button, and four drag boxes whose whole drag is one undo step.
use std::ops::RangeInclusive;

use super::widgets::{panel_button, panel_label, probe, section};
use super::{EditorSession, EditorUi};
use egui_macroquad::egui;
use hollow_steps::editor::{RoomDraft, Selection};
use hollow_steps::editor_history::{tracked, History};
use hollow_steps::editor_tools::EditorTool;
use hollow_steps::puzzle::MIN_PIECE_SIZE;

/// The widest or tallest a platform can be set to in the panel; the room still has to fit it.
const MAX_SIDE: f32 = 2000.0;
pub(super) const SIZE: RangeInclusive<f32> = MIN_PIECE_SIZE..=MAX_SIDE;

/// The button `label`, which adds a platform with `add` and selects it.
pub(super) fn add_button(
    ui: &mut egui::Ui,
    editor: &mut EditorSession,
    state: &mut EditorUi,
    label: &str,
    add: impl FnOnce(&mut RoomDraft) -> Result<Selection, String>,
) {
    if !panel_button(ui, label) {
        return;
    }
    match tracked(&mut state.history, editor, |e| add(&mut e.draft)) {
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

/// One drag box: its label, range and unit (`" s"` is a time, anything else is stepped whole).
pub(super) struct Row<'a> {
    pub label: &'static str,
    pub value: &'a mut f32,
    pub range: RangeInclusive<f32>,
    pub unit: &'static str,
}

/// What a platform panel draws for the selected one.
pub(super) struct Section<T> {
    pub title: &'static str,
    /// Names the grid and the probes tests find the rows by.
    pub id: (&'static str, &'static str),
    pub footer: &'static str,
    pub rows: for<'a> fn(&'a mut T) -> [Row<'a>; 4],
    pub set: fn(&mut RoomDraft, usize, T) -> Result<(), String>,
}

/// The fields of platform `index`, whose numbers are `current`.
pub(super) fn draw<T: Copy + PartialEq>(
    ui: &mut egui::Ui,
    editor: &mut EditorSession,
    state: &mut EditorUi,
    index: usize,
    current: T,
    spec: Section<T>,
) {
    let (grid, probe_name) = spec.id;
    section(ui, spec.title, |ui| {
        let mut edited = current;
        let rows = egui::Grid::new(grid).num_columns(2).show(ui, |ui| {
            (spec.rows)(&mut edited).map(|row| draw_row(ui, probe_name, row))
        });
        if rows.inner.iter().any(|row| row.drag_started()) {
            state.history.begin_gesture(&editor.draft);
        }
        if edited != current {
            apply(editor, &mut state.history, |draft| {
                (spec.set)(draft, index, edited)
            });
        }
        if rows.inner.iter().any(|row| row.drag_stopped()) {
            state.history.end_gesture(&editor.draft);
        }
        panel_label(ui, spec.footer);
    });
}

fn draw_row(ui: &mut egui::Ui, probe_name: &'static str, row: Row) -> egui::Response {
    panel_label(ui, row.label);
    let seconds = row.unit == " s";
    let response = ui.add(
        egui::DragValue::new(row.value)
            .range(row.range)
            .speed(if seconds { 0.05 } else { 1.0 })
            .fixed_decimals(usize::from(seconds))
            .suffix(row.unit),
    );
    probe(ui, || {
        (egui::Id::new((probe_name, row.label)), response.rect)
    });
    ui.end_row();
    response
}

/// Applies an edit made this frame, the same way as `puzzle_panel`: a refused value leaves the
/// draft as it was and says why.
fn apply(
    editor: &mut EditorSession,
    history: &mut History,
    change: impl FnOnce(&mut RoomDraft) -> Result<(), String>,
) {
    let change = |e: &mut EditorSession| change(&mut e.draft);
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
