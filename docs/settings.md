## Settings and the title screen: design note

The game opens on a **title screen** (Play, Settings, Quit). **Settings** is one screen with
two entry points: the title's Settings button and the pause menu's Settings. Above the
keybind rows (see `docs/keybinds.md`) it has three rows that are saved in `settings.ron`.

### The file

`settings.ron` sits in the config folder next to `keybinds.ron` and `profile.ron`
(`keybinds::default_dir`, so `HOLLOW_STEPS_CONFIG` applies; folders are listed in
`docs/keybinds.md`). Like `profile.ron` it has a `version` field (now 1):

    (
        version: 1,
        master_volume: 100,
        fullscreen: false,
        shake_percent: 100,
    reduce_flashing: false,
    )

| Field           | Values        | Default | What it does                                      |
|-----------------|---------------|---------|---------------------------------------------------|
| `master_volume` | 0 to 100      | 100     | Scales every sound's volume                       |
| `fullscreen`    | true or false | false   | Window mode                                       |
| `shake_percent` | 0 to 100      | 100     | Scales the screen shake; 0 turns it off           |
| `reduce_flashing` | true or false | false | Holds flashes steady and drops the bright ones; a file without it loads as false |

- All three fields are required and unknown fields are refused. A value over 100 is a bad
  file, not a clamp.
- **A file that cannot be used** (it does not parse, a field is missing, unknown or out of
  range, or the `version` is not 1) is moved to `settings.ron.bak`, replacing an older
  `.bak`; the defaults are used, and the reason is shown on screen like a failed reload (the
  banner stays until F5, as for `profile.ron`). A missing file is just the defaults, with no
  message. Nothing is written until a setting changes.
- Writes go through a temporary file moved into place (`tuning::write_staged`), and the
  folder is created if it is missing. A failed save keeps the change for this run and shows
  the reason.
- Hand edits take a restart (F5 does not re-read the file).
- The helpers for the folder, the staged write and the `.bak` rule are shared with
  `profile.ron` and `keybinds.ron` in `src/config_file.rs`. (`keybinds.ron` itself still
  leaves a bad file alone instead of setting it aside; see `docs/keybinds.md`.)

### How each setting applies

- **Volume**: `sound::plan_scaled(events, level)` multiplies each cue's volume by the audio
  config's master volume and by `Settings::volume_factor()` (0.0 to 1.0). `effects.handle`
  gets the factor from `main.rs`. At 0 every cue is planned at volume 0. The plan is the
  same with the `audio` cargo feature off (`docs/audio.md`); only the sound bank plays it.
- **Screen shake**: `GameState::shake_offset` is `feel::shake_offset` times
  `Settings::shake_factor()`, so 0 gives no offset at all. **Hit-stop is not scaled**, and
  neither is the health bar's own damage shake (`hud_damage`); only the camera shake is.
- **Fullscreen**: applied in `main.rs` only (`apply_fullscreen`, once a frame, when the
  setting differs from the window). It calls `macroquad::window::set_fullscreen`; leaving
  fullscreen on Windows and Linux also asks for the 960x540 window back, because miniquad
  would otherwise keep the screen-sized window. The window always starts windowed and is
  switched to fullscreen on the first frame if the file says so.

### The Settings screen

- Rows, top to bottom: Volume, Screen shake, Fullscreen, Reduce flashing, the keybind rows, Reset keybinds,
  Back. Up/Down (or W/S) move between them; the pause menu's navigation keys still work
  whatever the keybinds are.
- **Volume and Screen shake** are sliders. Left/Right (or A/D) change them in steps of 5,
  clamped at 0 and 100. The mouse also works: click or drag on the bar to set it (snapped to
  steps of 5); it keeps following the pointer while the button is held, even outside the bar.
- **Fullscreen** is a toggle: Enter, or a click.
- **Reduce flashing** is a toggle: warnings and hurt tints stay steady, and blast and victory or death
  flashes are left out. Timing is unchanged.
- Changes apply at once. They are saved **when the screen is left** (Back, Escape, or
  closing the window with the screen open) and only if something changed, so dragging a slider
  does not write the file every frame.
- The layout is pure (`src/pause_menu/layout.rs`: `setting_rects`, `value_rect`,
  `setting_at`, `slider_at`, `slider_percent`) and uses the virtual 960x540 resolution; the
  rows are shorter than the old ones so that all of them fit.

### The title screen

- `src/title_menu.rs` is pure: `TitleItem` (Play, Settings, Quit), `TitleMenu` (the
  selection, wrapping), `button_rects`, `title_origin` and `item_at`, placed with
  `camera::anchored` on the virtual screen (no pixel constants of the window).
  `src/title_screen.rs` turns this frame's keys and mouse into calls and draws it; it has no
  art, just the name and three buttons over the dimmed, frozen hub.
- `GameState::try_new` starts in play, as it always did, so tests are not on the title.
  Only `main.rs` calls `open_title()`. While the title is open `is_paused()` is true, so
  nothing in the world updates; Escape, the inventory and the map keys, F2 and the pause menu
  do nothing there.
- **Play** closes the title: the game is in the hub with the profile as it was loaded.
  **Settings** opens the Settings screen on its own (`PauseMenu::open_settings_only`), so
  Back and Escape return to the title instead of to a pause menu. **Quit** ends the program.
- The pause menu's **Exit** no longer ends the program. `GameState::exit_to_title`:
  1. In a test room, Exit goes back to the editor, as F2 does (the unsaved draft would
     otherwise be left behind); the title is not opened.
  2. Otherwise a run in progress is abandoned, banking its coins as abandoned exactly as
     the pause menu's Abandon run does (`coin_keep_percent`), the hub is rebuilt, and the
     title opens.
  3. If the profile could not be saved, the reason is shown like a failed reload; the title
     opens anyway and the session keeps the balance.
  `pause_activate(Exit)` still only reports `PauseOutcome::Exit`; `main.rs` calls
  `exit_to_title` and resets the effects, camera and input latch.
- There is no Continue on the title: runs are not saved in the middle.

### Not in this version

A reduce-flashing switch, a resolution or vsync setting, and a Continue button. The title
has no art.

### Where the code is

`src/settings.rs` (+ `settings/tests.rs`), `src/config_file.rs`, `src/game/settings_link.rs`
(`GameState` owns the settings and saves them), `src/title_menu.rs`, `src/game/title_link.rs`,
`src/title_screen.rs`, `src/pause_menu.rs` and `pause_menu/layout.rs` (the Settings rows),
`src/pause_input.rs` and `src/hud.rs` (keys, mouse, drawing), `src/main.rs` (loads the file,
applies fullscreen, opens the title). Tests: `src/game/settings_tests.rs`,
`src/game/settings_screen_tests.rs`, `src/game/title_tests.rs`,
`src/pause_menu/settings_tests.rs`, `src/title_menu/tests.rs`.
