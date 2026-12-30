use hollow_steps::assets;
use hollow_steps::editor::{EditorSession, Selection};
use hollow_steps::editor_guard::{GuardStep, GuardedAction};
use hollow_steps::game::{TitleOutcome, VIEW_HEIGHT, VIEW_WIDTH};
use hollow_steps::keybinds::{self, Action, Keybinds};
use hollow_steps::pause_menu::PauseOutcome;
use hollow_steps::player::PlayerInput;
use hollow_steps::player_body::PlayerBody;
use hollow_steps::profile;
use hollow_steps::search::SearchList;
use hollow_steps::seed::SeedSource;
use hollow_steps::settings;
use hollow_steps::shot;
use hollow_steps::timestep::{FixedStep, InputLatch};
use macroquad::prelude::*;
mod backdrop_draw;
mod body_draw;
mod charm_input;
mod charm_panel;
mod editor_panel;
mod editor_ui;
mod editor_visuals;
mod effects;
mod hud;
mod hud_bars_draw;
mod hud_charms;
mod hud_map;
mod hud_notice;
mod hud_pause;
mod hud_run;
mod hud_shop;
mod panel_parts;
mod pause_input;
mod player_panel;
mod postfx_pass;
mod presentation;
mod scene;
mod scene_actors;
mod scene_danger;
mod scene_enemy_bars;
mod scene_exits;
mod scene_hazards;
mod scene_pickups;
mod scene_puzzles;
mod scene_shop;
mod scene_tiles;
mod screen_juice;
mod shop_input;
mod shot_run;
mod sprite_draw;
mod startup;
mod terrain_canvas;
mod terrain_draw;
mod tile_draw;
mod title_scene;
mod title_screen;
mod tuning_panel;
mod ui_draw;
mod upgrade_panel;
use editor_ui::{draw_editor, EditorUi};
use presentation::Presentation;
use startup::present;

/// Where this launch's run seeds start: the system clock in nanoseconds (0 if the clock is set
/// before 1970). The only place the game reads the clock for a seed.
fn clock_start() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_nanos() as u64)
}

fn window_conf() -> Conf {
    Conf {
        window_title: "Hollow Steps".to_owned(),
        window_width: VIEW_WIDTH as i32,
        window_height: VIEW_HEIGHT as i32,
        window_resizable: true,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    // `--shot` pictures one frame and exits before any config file is named (`shot_run`).
    let args: Vec<String> = std::env::args().skip(1).collect();
    match shot::parse(&args) {
        Ok(None) => {}
        Ok(Some(request)) => {
            if let Err(error) = shot_run::run(&request).await {
                eprintln!("{error}");
                std::process::exit(1);
            }
            return;
        }
        Err(error) => {
            eprintln!("{error}");
            std::process::exit(2);
        }
    }
    // The world and HUD are drawn at the virtual resolution into this target, which is
    // then scaled to the window with letterboxing.
    let view = vec2(VIEW_WIDTH, VIEW_HEIGHT);
    let screen = render_target(VIEW_WIDTH as u32, VIEW_HEIGHT as u32);
    screen.texture.set_filter(FilterMode::Linear);
    let mut game = startup::load_game(&screen, view).await;
    // A drawing settings file or player body that cannot be used is shown like a failed reload.
    let (mut presentation, error) = Presentation::load(&game, screen, view);
    let mut reload_result = error.map(Err);
    // The saved keybinds live in the user's config folder; a file that cannot be used is shown
    // like a failed reload and the shipped keys apply.
    if let Some(path) = keybinds::default_path() {
        if let Err(error) = game.use_keybinds_file(path) {
            reload_result = Some(Err(error));
        }
    }
    // The saved profile (banked coins, tier, clears) lives next to the keybinds; a file that
    // cannot be used is set aside as profile.ron.bak, a fresh profile is used, and the reason
    // is shown like a failed reload.
    if let Some(path) = profile::default_path() {
        if let Err(error) = game.use_profile_file(path) {
            reload_result = Some(Err(error));
        }
    }
    // Volume, fullscreen and screen shake; a file that cannot be used is set aside as
    // settings.ron.bak and the defaults apply, shown like a failed reload.
    if let Some(path) = settings::default_path() {
        if let Err(error) = game.use_settings_file(path) {
            reload_result = Some(Err(error));
        }
    }
    // The window starts windowed; `apply_fullscreen` keeps it in step with the setting.
    let mut fullscreen = false;
    // The run seeds start from the system clock, read here and nowhere else, so a test (which
    // never calls this) is never random. A fresh start every launch, the same seed on request.
    game.use_seed_source(SeedSource::new(clock_start()));
    // The game opens on the title screen; a new `GameState` on its own starts in play.
    game.open_title();
    let mut reload_scroll = 0;
    let mut editor_ui = EditorUi::default();
    let mut body_debug = false;
    let mut tuning_panel = tuning_panel::TuningPanel::default();
    // True while a text box in the tuning window has focus, so typing does not reach the game.
    let mut ui_wants_keyboard = false;
    let body_debug_overlay = body_draw::BodyDebugOverlay::new();
    let mut fixed_step = FixedStep::default();
    let mut input_latch = InputLatch::default();
    // Whether a room from the editor was being played last frame.
    let mut testing = false;
    // Whether the editor was open last frame (a test room parks it, so it counts as closed).
    let mut was_editing = false;

    // The window's close button is handled here, so a run in progress is banked first. This is
    // set only now: the start-up error screen must stay closable.
    prevent_quit();
    // True while a window of the egui tools has the mouse, so a click does not reach the game.
    let mut ui_wants_pointer = false;

    loop {
        if is_quit_requested() {
            game.abandon_run_on_exit();
            break;
        }
        apply_fullscreen(game.settings().fullscreen, &mut fullscreen);
        if let Some(error) = game.take_settings_error() {
            reload_result = Some(Err(error));
        }
        let frame_seconds = get_frame_time();
        // F2 does nothing on the title or while the pause menu is open: unpause first.
        let f2_pressed =
            is_key_pressed(KeyCode::F2) && !game.pause_menu().is_open() && !game.title_open();
        if is_key_pressed(KeyCode::F3) {
            body_debug = !body_debug;
        }
        // F6 plays the room being edited (the Test room button does the same); a draft
        // that is not a valid room stays in the editor with the reason in its message.
        if is_key_pressed(KeyCode::F6) && game.editor().is_some() && !editor_ui.guard.is_open() {
            let _ = game.start_test_room();
        }
        if f2_pressed && game.testing_room() {
            // Back to the same editor session. Its UI state (undo history, selection, view)
            // stays as it was, unlike opening the editor fresh.
            let _ = game.end_test_room();
        } else if f2_pressed
            && game
                .editor_mut()
                .is_some_and(|session| editor_ui.cancel_link(session))
        {
            // F2 while an exit link is open is the link's Cancel; the editor stays open.
        } else if f2_pressed {
            // Opening the editor never asks anything; closing it with unsaved changes (in
            // this room or in a room a link parked) opens the Save / Discard / Cancel
            // dialog instead.
            let toggle = match game.editor() {
                Some(session) => {
                    editor_ui
                        .guard
                        .request_for(GuardedAction::Close, Some(session))
                        == GuardStep::Perform(GuardedAction::Close)
                }
                None => true,
            };
            if toggle {
                if let Err(error) = game.toggle_editor() {
                    reload_result = Some(Err(error));
                }
                editor_ui = editor_ui.for_new_session();
                fixed_step.reset();
                input_latch.clear();
            }
        }
        if game.testing_room() != testing {
            // A test room started or ended: the world changed under the camera and any
            // input or time left over from the other mode must not carry across.
            testing = game.testing_room();
            if testing {
                // The player wears the editor's unsaved look for the test.
                presentation.player_body = game.test_player_body();
            }
            presentation.restart(&game);
            fixed_step.reset();
            input_latch.clear();
        }
        let editing = game.editor().is_some();
        if was_editing && !editing && !testing {
            // The editor closed: the player has the look on disk again (a Save wrote it,
            // a Discard dropped the unsaved one).
            match PlayerBody::load(&assets::assets_root()) {
                Ok(body) => presentation.player_body = body,
                Err(error) => reload_result = Some(Err(error)),
            }
        }
        was_editing = editing;
        if game.editor().is_some() {
            ui_wants_keyboard = false;
            draw_editor(&mut game, &mut editor_ui, body_debug, &body_debug_overlay);
            if game.editor().is_none() && !game.testing_room() {
                // The dialog (Save or Discard) closed the editor.
                editor_ui = editor_ui.for_new_session();
                fixed_step.reset();
                input_latch.clear();
            }
            next_frame().await;
            continue;
        }
        if is_key_pressed(KeyCode::F4) {
            tuning_panel.toggle();
        }
        if is_key_pressed(KeyCode::F5) {
            reload_result = Some(game.reload_rooms().and_then(|()| presentation.reload()));
            reload_scroll = 0;
        }
        if game.title_open() {
            // The title takes all the input; the world behind it stands still.
            if title_screen::handle(&mut game, view, !ui_wants_keyboard) == TitleOutcome::Quit {
                break;
            }
        } else {
            if !ui_wants_keyboard {
                if is_key_pressed(KeyCode::Escape) {
                    // Closes the inventory or the map, else opens or closes the pause menu
                    // (or backs out of its Settings screen).
                    game.press_escape();
                } else if game.keybinds().triggered(Action::Inventory, is_key_pressed) {
                    game.toggle_inventory();
                } else if game.keybinds().triggered(Action::Map, is_key_pressed) {
                    game.toggle_map();
                }
            }
            charm_input::handle(&mut game, view, !ui_wants_keyboard);
            shop_input::handle(&mut game, view, !ui_wants_keyboard, !ui_wants_pointer);
            let exit = pause_input::handle(&mut game, view, !ui_wants_keyboard);
            let exit = exit == PauseOutcome::Exit;
            if exit {
                // Exit gives up a run in progress and goes back to the title screen.
                if let Err(error) = game.exit_to_title() {
                    reload_result = Some(Err(error));
                }
            }
            let left_result =
                hud_run::handle_result_input(&mut game, !ui_wants_keyboard, !ui_wants_pointer);
            if exit || left_result {
                // Back in the hub: the world changed under the effects and the camera.
                presentation.restart(&game);
                fixed_step.reset();
                input_latch.clear();
            }
        }
        // Edge input is latched until a tick consumes it; only the first tick of a frame
        // sees it, while held input applies to every tick. Nothing reaches the player while
        // the pause menu is open.
        let menu_open = game.pause_menu().is_open() || game.title_open();
        input_latch.record(if ui_wants_keyboard || menu_open {
            PlayerInput::default()
        } else {
            read_player_input(game.keybinds())
        });
        for _ in 0..fixed_step.advance(frame_seconds) {
            let input = input_latch.take_tick();
            presentation.tick(&mut game, input, fixed_step.step_seconds());
        }
        let volume = game.settings().volume_factor();
        presentation.deliver_events(&mut game, volume);

        let (frame, world_view) = presentation.draw(&game, get_time() as f32);
        if let Some(result) = &reload_result {
            hud::draw_reload_result(
                result,
                "Reload failed - F5 to retry",
                &mut reload_scroll,
                view,
            );
        }
        let letterbox = present(&frame, view);
        // Drain the integration's event subscription while the editor is closed, so reopening
        // cannot replay earlier gameplay clicks or keys into its controls.
        egui_macroquad::ui(|ctx| {
            tuning_panel::scroll_from_wheel(ctx, mouse_wheel());
            tuning_panel.draw(ctx, &mut game);
            ui_wants_keyboard = ctx.wants_keyboard_input();
            ui_wants_pointer = ctx.wants_pointer_input();
        });
        egui_macroquad::draw();
        if body_debug {
            // The overlay draws in window space, so project world points through the
            // camera and letterbox.
            let top_left = world_view.point();
            body_draw::draw_body_debug_overlay(
                &body_debug_overlay,
                &game.room().enemies,
                game.room().boss_special.as_ref(),
                game.player().position(),
                |position| letterbox.offset + (position - top_left) * letterbox.scale,
                letterbox.scale,
            );
        }
        next_frame().await;
    }
}

/// Switches the window to or from fullscreen when the setting `wanted` differs from what the
/// window was last told (`current`).
fn apply_fullscreen(wanted: bool, current: &mut bool) {
    if wanted == *current {
        return;
    }
    *current = wanted;
    set_fullscreen(wanted);
    // macOS restores the old window size itself; elsewhere it would stay screen-sized.
    if !wanted && !cfg!(target_os = "macos") {
        request_new_screen_size(VIEW_WIDTH, VIEW_HEIGHT);
    }
}

/// This frame's keys as the player's intent, through the current keybinds.
fn read_player_input(binds: &Keybinds) -> PlayerInput {
    keybinds::player_input(binds, is_key_down, is_key_pressed)
}
