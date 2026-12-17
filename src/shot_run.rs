//! `--shot`: stages the game, runs it for a fixed time, draws one real frame and writes it as a
//! PNG at the virtual resolution. No config file is ever named, so the player's keybinds, profile
//! and settings are neither read nor written.

use std::path::Path;

use hollow_steps::game::{GameState, VIEW_HEIGHT, VIEW_WIDTH};
use hollow_steps::player::PlayerInput;
use hollow_steps::shot::{Shot, Swing, SETTLE_TICKS, SWING_TICKS};
use hollow_steps::timestep::FixedStep;
use macroquad::prelude::*;

use crate::presentation::Presentation;
use crate::startup::present;

pub async fn run(shot: &Shot) -> Result<(), String> {
    let view = vec2(VIEW_WIDTH, VIEW_HEIGHT);
    let screen = render_target(VIEW_WIDTH as u32, VIEW_HEIGHT as u32);
    screen.texture.set_filter(FilterMode::Linear);
    let mut game = GameState::new()?;
    game.stage_world(shot)?;
    let (mut presentation, error) = Presentation::load(&game, screen, view);
    // A broken settings file would give a picture that only looks right.
    if let Some(error) = error {
        return Err(error);
    }

    let step = FixedStep::default().step_seconds();
    let mut ticks = 0;
    let mut tick = |game: &mut GameState, presentation: &mut Presentation, input| {
        presentation.tick(game, input, step);
        // Silent: a build with the audio feature plays nothing for a screenshot.
        presentation.deliver_events(game, 0.0);
        ticks += 1;
    };
    for _ in 0..SETTLE_TICKS {
        tick(&mut game, &mut presentation, PlayerInput::default());
    }
    if let Some(swing) = shot.attack {
        if let Some(at) = shot.at {
            game.stage_player(at);
            presentation.snap_camera(&game);
        }
        let held = PlayerInput {
            up_held: swing == Swing::Up,
            down_held: swing == Swing::Down,
            ..PlayerInput::default()
        };
        let press = PlayerInput {
            attack_pressed: true,
            ..held
        };
        tick(&mut game, &mut presentation, press);
        for _ in 1..SWING_TICKS {
            tick(&mut game, &mut presentation, held);
        }
    }
    game.stage_screen(shot)?;
    presentation.deliver_events(&mut game, 0.0);

    let clock = ticks as f32 * step;
    // The first frame fills the font's glyph cache; the picture is taken from the second.
    presentation.draw(&game, clock);
    next_frame().await;
    let (frame, _) = presentation.draw(&game, clock);
    present(&frame, view);
    save(&frame, &shot.file)?;
    next_frame().await;
    Ok(())
}

fn save(frame: &RenderTarget, file: &Path) -> Result<(), String> {
    let mut picture = frame.texture.get_texture_data();
    // Translucent drawing leaves the target's alpha below full, and the window shows the target
    // over black (`present`), so the file gets the same blend.
    for pixel in picture.bytes.as_chunks_mut::<4>().0 {
        let alpha = u16::from(pixel[3]);
        for channel in &mut pixel[..3] {
            *channel = ((u16::from(*channel) * alpha + 127) / 255) as u8;
        }
        pixel[3] = u8::MAX;
    }
    let name = file
        .to_str()
        .ok_or_else(|| format!("{}: not a usable file name", file.display()))?;
    let cannot = |error: std::io::Error| format!("{name}: {error}");
    if let Some(folder) = file
        .parent()
        .filter(|folder| !folder.as_os_str().is_empty())
    {
        std::fs::create_dir_all(folder).map_err(cannot)?;
    }
    // `export_png` panics on a file it cannot write, so that is found out here first.
    std::fs::File::create(file).map_err(cannot)?;
    picture.export_png(name);
    Ok(())
}
