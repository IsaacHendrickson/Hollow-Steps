use super::super::history_panel::apply_history;
use super::super::test_support::{click, drawn_text, editing_game as editor};
use super::*;
use hollow_steps::editor_history::HistoryKey;

/// One pass of the whole panel in a tall window; returns what it drew.
fn pass(
    ctx: &egui::Context,
    events: Vec<egui::Event>,
    editor: &mut EditorSession,
    state: &mut EditorUi,
) -> String {
    let output = ctx.run(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(960.0, 3000.0),
            )),
            events,
            ..Default::default()
        },
        |ctx| {
            super::super::draw_panel(ctx, editor, state);
        },
    );
    drawn_text(&output)
}

fn ready(editor: &mut EditorSession, state: &mut EditorUi) -> (egui::Context, String) {
    let ctx = egui::Context::default();
    let mut text = String::new();
    for _ in 0..3 {
        text = pass(&ctx, vec![], editor, state);
    }
    (ctx, text)
}

fn click_panel(ctx: &egui::Context, label: &str, editor: &mut EditorSession, state: &mut EditorUi) {
    let rect: egui::Rect = ctx
        .data(|data| data.get_temp(egui::Id::new(("button", label))))
        .unwrap_or_else(|| panic!("no {label} button"));
    for events in click(rect.center()) {
        pass(ctx, events, editor, state);
    }
    pass(ctx, vec![], editor, state);
    pass(ctx, vec![], editor, state);
}

/// A drag to the right across the field labelled `label`.
fn drag_field(
    ctx: &egui::Context,
    label: &str,
    distance: f32,
    editor: &mut EditorSession,
    state: &mut EditorUi,
) {
    let field: egui::Rect = ctx
        .data(|data| data.get_temp(egui::Id::new(("crumble field", label))))
        .unwrap_or_else(|| panic!("no {label} field"));
    let start = field.center();
    let button = |pressed, pos| egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: Default::default(),
    };
    pass(ctx, vec![egui::Event::PointerMoved(start)], editor, state);
    pass(ctx, vec![button(true, start)], editor, state);
    for i in 1..=4 {
        let to = start + egui::vec2(distance / 4.0 * i as f32, 0.0);
        pass(ctx, vec![egui::Event::PointerMoved(to)], editor, state);
    }
    assert!(state.history.gesture_open(), "the drag is open mid-way");
    let end = start + egui::vec2(distance, 0.0);
    pass(ctx, vec![button(false, end)], editor, state);
    pass(ctx, vec![], editor, state);
}

#[test]
fn the_button_adds_a_selected_platform_in_one_undo_step_and_explains_its_marker() {
    let mut game = editor();
    let editor = game.editor_mut().unwrap();
    let mut state = EditorUi::default();
    let before = editor.draft.clone();
    let (ctx, text) = ready(editor, &mut state);
    assert!(text.contains("Add crumbling platform"), "{text}");
    assert!(!text.contains("Sand:") && !text.contains("Falls after"));

    click_panel(&ctx, "Add crumbling platform", editor, &mut state);
    assert_eq!(editor.draft.layout.crumbles.len(), 1);
    assert_eq!(state.selected, Some(Selection::Crumble(0)));
    assert!(editor.dirty && editor.has_unsaved());
    let text = pass(&ctx, vec![], editor, &mut state);
    for expected in [
        "Sand: crumbling platform",
        "Platform width",
        "Platform height",
        "Falls after",
        "Back after",
    ] {
        assert!(text.contains(expected), "missing {expected:?} in {text}");
    }

    click_panel(&ctx, "Undo", editor, &mut state);
    assert_eq!(editor.draft, before);
    assert!(!state.history.can_undo());
}

#[test]
fn dragging_a_time_is_one_undo_step_and_stops_at_its_limit() {
    let mut game = editor();
    let editor = game.editor_mut().unwrap();
    let mut state = EditorUi::default();
    let (ctx, _) = ready(editor, &mut state);
    click_panel(&ctx, "Add crumbling platform", editor, &mut state);
    let added = editor.draft.clone();

    drag_field(&ctx, "Falls after", 2000.0, editor, &mut state);
    assert_eq!(
        editor.draft.layout.crumbles[0].delay_seconds,
        MAX_DELAY_SECONDS
    );
    apply_history(editor, &mut state, HistoryKey::Undo);
    assert_eq!(editor.draft, added, "the whole drag was one step");

    // Undo drops the selection: pick the platform again so its fields are drawn.
    state.selected = Some(Selection::Crumble(0));
    pass(&ctx, vec![], editor, &mut state);
    pass(&ctx, vec![], editor, &mut state);

    drag_field(&ctx, "Back after", -2000.0, editor, &mut state);
    assert_eq!(
        editor.draft.layout.crumbles[0].respawn_seconds,
        MIN_RESPAWN_SECONDS
    );
}
