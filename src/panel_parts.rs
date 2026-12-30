//! What the editor's Player, Charms and Upgrades panels draw and track the same way: who has the
//! undo keys, the footer buttons, the save status and the rows of one list entry.

use egui_macroquad::egui;
use hollow_steps::editor_history::HistoryKey;
use hollow_steps::tuning::FieldSpec;

use crate::editor_panel::widgets::{panel_button, panel_label, probe};

use crate::player_panel::{draw_field, FieldEdit, FieldRow, Status};

/// The width of the name column in every row.
pub(crate) const LABEL_WIDTH: f32 = 110.0;

/// A number the panel refused: the entry's id, the field and the reason.
pub(crate) type Refused = Option<(String, &'static str, String)>;

/// A press inside the panel gives it the undo keys; a press anywhere else takes them away.
/// Returns whether a mouse button is down, which makes a change part of a drag.
pub(crate) fn track_focus(ui: &egui::Ui, focused: &mut bool) -> bool {
    let (down, pressed_at) = ui.input(|input| {
        (
            input.pointer.any_down(),
            input
                .pointer
                .any_pressed()
                .then(|| input.pointer.interact_pos())
                .flatten(),
        )
    });
    if let Some(at) = pressed_at {
        *focused = ui.clip_rect().contains(at);
    }
    down
}

/// Which footer buttons were clicked this frame.
#[derive(Default)]
pub(crate) struct Footer {
    pub save: bool,
    pub history: Option<HistoryKey>,
    pub reset_all: bool,
}

/// Save, Undo, Redo and Reset all. `save` is the Save button's text; `noun` names what Undo and
/// Redo step through.
pub(crate) fn footer(ui: &mut egui::Ui, save: &str, noun: &str) -> Footer {
    ui.separator();
    let mut clicked = Footer {
        save: panel_button(ui, save),
        ..Footer::default()
    };
    if panel_button(ui, format!("Undo {noun} edit").as_str()) {
        clicked.history = Some(HistoryKey::Undo);
    }
    if panel_button(ui, format!("Redo {noun} edit").as_str()) {
        clicked.history = Some(HistoryKey::Redo);
    }
    clicked.reset_all = panel_button(ui, "Reset all");
    clicked
}

/// What the last Save did.
pub(crate) fn status_line(ui: &mut egui::Ui, status: &Status) {
    match status {
        Status::Quiet => {}
        Status::Saved(path) => panel_label(ui, &format!("Saved to {path}")),
        Status::Error(message) => error_line(ui, message),
    }
}

pub(crate) fn error_line(ui: &mut egui::Ui, message: &str) {
    ui.add(egui::Label::new(egui::RichText::new(message).color(egui::Color32::LIGHT_RED)).wrap());
}

/// The entry's stable id, which cannot be edited.
pub(crate) fn id_row(ui: &mut egui::Ui, label: &str, id: &str, hover: &str) {
    ui.horizontal(|ui| {
        ui.add_sized([LABEL_WIDTH, 20.0], egui::Label::new(label));
        ui.label(id).on_hover_text(hover);
    });
}

/// A text box in its row. Returns the new text when it was edited this frame. `id` keys the
/// widget and the probe tests find it by.
pub(crate) fn text_row(
    ui: &mut egui::Ui,
    label: &str,
    id: (&'static str, &str, &'static str),
    mut text: String,
    max_chars: usize,
) -> Option<String> {
    ui.horizontal(|ui| {
        ui.add_sized([LABEL_WIDTH, 20.0], egui::Label::new(label));
        let response = ui.add(
            egui::TextEdit::singleline(&mut text)
                .id_salt(id)
                .char_limit(max_chars)
                .desired_width(f32::INFINITY),
        );
        probe(ui, || (egui::Id::new(id), response.rect));
        response.changed().then_some(text)
    })
    .inner
}

/// A drop-down of `options` in its row. Returns the option clicked this frame.
pub(crate) fn combo_row<T: Copy + PartialEq>(
    ui: &mut egui::Ui,
    label: &str,
    id: (&'static str, &str),
    current: T,
    options: impl IntoIterator<Item = T>,
    text: impl Fn(T) -> &'static str,
) -> Option<T> {
    let mut picked = None;
    ui.horizontal(|ui| {
        ui.add_sized([LABEL_WIDTH, 20.0], egui::Label::new(label));
        let combo = egui::ComboBox::from_id_salt(id)
            .selected_text(text(current))
            .show_ui(ui, |ui| {
                for option in options {
                    if ui
                        .selectable_label(option == current, text(option))
                        .clicked()
                    {
                        picked = Some(option);
                    }
                }
            });
        probe(ui, || (egui::Id::new(id), combo.response.rect));
    });
    picked
}

/// What an entry's own buttons asked for this frame.
pub(crate) enum Request {
    Reset(usize),
    Delete(usize),
}

/// The Reset and Delete buttons under entry `index`. `noun` is "charm" or "upgrade"; `probes`
/// are the two ids tests find the buttons by.
pub(crate) fn entry_buttons(
    ui: &mut egui::Ui,
    noun: &str,
    probes: [(&'static str, &str); 2],
    index: usize,
    dirty: bool,
    delete_hover: &str,
    request: &mut Option<Request>,
) {
    let [reset_id, delete_id] = probes;
    ui.horizontal(|ui| {
        let reset = ui
            .add_enabled(dirty, egui::Button::new(format!("Reset {noun}")))
            .on_hover_text(format!(
                "Back to the saved {noun} (a new {noun} is removed)"
            ))
            .on_disabled_hover_text(format!("Same as the saved {noun}"));
        probe(ui, || (egui::Id::new(reset_id), reset.rect));
        if reset.clicked() {
            *request = Some(Request::Reset(index));
        }
        let delete = ui
            .button(format!("Delete {noun}"))
            .on_hover_text(delete_hover);
        probe(ui, || (egui::Id::new(delete_id), delete.rect));
        if delete.clicked() {
            *request = Some(Request::Delete(index));
        }
    });
}

/// A drag box with the field's unit and range (the Player panel's row).
pub(crate) fn number_row(
    ui: &mut egui::Ui,
    spec: &FieldSpec,
    value: f32,
    problem: Option<&str>,
) -> FieldEdit {
    draw_field(
        ui,
        FieldRow {
            spec,
            value,
            label_width: LABEL_WIDTH,
            dirty: None,
            problem,
        },
    )
}

/// Puts a dragged or typed number into `draft`, or remembers why it was refused.
pub(crate) fn apply_number<D>(
    draft: &mut D,
    refused: &mut Refused,
    id: &str,
    key: &'static str,
    edit: FieldEdit,
    set: impl FnOnce(&mut D, f32) -> Result<(), String>,
) {
    if let Some(value) = edit.value {
        *refused = set(draft, value)
            .err()
            .map(|message| (id.to_owned(), key, message));
    }
    if let Some(message) = edit.rejected {
        *refused = Some((id.to_owned(), key, message));
    }
}
