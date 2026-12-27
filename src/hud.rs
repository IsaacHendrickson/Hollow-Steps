//! Heads-up display drawn in virtual-resolution space, anchored to the screen edges.

use std::path::Path;

use hollow_steps::boss_special::SpecialAttack;
use hollow_steps::camera::{anchored, Anchor};
use hollow_steps::events::LocatedEvent;
use hollow_steps::game::GameState;
use hollow_steps::hud_bars::{fillable_bar, layout_bars, HudConfig};
use hollow_steps::hud_damage::HudFeedback;
use hollow_steps::hud_layout::{boss_caption, boss_fill};
use hollow_steps::particles::ParticleConfig;
use hollow_steps::room::Room;
use hollow_steps::room_name::room_title;
use macroquad::prelude::*;

use crate::effects::draw_particles;
use crate::hud_bars_draw::draw_bars;
use crate::hud_charms::draw_charms;
use crate::hud_run;
use crate::sprite_draw::snap;
use crate::ui_draw;

/// How far below the mana bar's gap the coin row's anchor sits, clear of the coin's top.
const COUNTER_INSET: f32 = 8.0;
/// Reward gold and danger pink-red, as `docs/art-direction.md` names them.
const COIN: Color = Color::new(1.0, 0.83, 0.36, 1.0);
const DANGER: Color = Color::new(1.0, 0.31, 0.427, 1.0);

/// The HUD's settings (`data/hud.ron`) and the health bar's damage feedback: its shake and a
/// particle emitter of its own that draws in screen space, never through the world camera.
pub struct Hud {
    config: HudConfig,
    feedback: HudFeedback,
}

impl Hud {
    /// Loads `hud.ron` from `assets` (or the defaults); `particles` are the particle settings
    /// the world's effects run on, which hold the `hud_damage` burst. An invalid file falls
    /// back to the defaults and the reason comes back so it can be shown on screen.
    pub fn load(assets: &Path, particles: &ParticleConfig) -> (Self, Option<String>) {
        let (config, error) = match HudConfig::load(assets) {
            Ok(config) => (config, None),
            Err(error) => (HudConfig::default(), Some(error)),
        };
        let hud = Self {
            config,
            feedback: HudFeedback::new(particles.clone()),
        };
        (hud, error)
    }

    /// Re-reads the settings and takes the current particle settings. Nothing changes if the
    /// file is invalid.
    pub fn reload(&mut self, assets: &Path, particles: &ParticleConfig) -> Result<(), String> {
        self.config = HudConfig::load(assets)?;
        self.feedback.set_particle_config(particles.clone());
        Ok(())
    }

    /// Reacts to a frame's events: damage shakes the health bar and throws off particles.
    /// `base_max_health` is the maximum health at the baseline, before charms and permanent
    /// upgrades: with the maximum below it the end of the bar is locked, and the burst is measured
    /// against the part that can hold health.
    pub fn handle(
        &mut self,
        events: &[LocatedEvent],
        view: Vec2,
        max_health: f32,
        base_max_health: f32,
    ) {
        let bar = fillable_bar(self.config.health_anchor(view), max_health, base_max_health);
        self.feedback.handle(&self.config, bar, max_health, events);
    }

    /// Moves the shake and the particles on by one fixed tick.
    pub fn update(&mut self, delta_seconds: f32) {
        self.feedback.update(&self.config, delta_seconds);
    }

    /// Stops the shake and drops the particles, for when the world changes under them.
    pub fn clear(&mut self) {
        self.feedback.clear();
    }

    /// Draws the damage particles. Call after the HUD, with the HUD's camera set.
    pub fn draw_particles(&self) {
        draw_particles(self.feedback.particles());
    }
}

/// The HUD over the world. `title_alpha` is how strongly the room's name shows.
pub fn draw_hud(game: &GameState, hud: &Hud, view: Vec2, title_alpha: f32) {
    let room = game.room();
    let player = game.player();
    let margin = 24.0;

    // Top left: the health and mana bars with their icons, then the coin and item counters.
    let config = &hud.config;
    let layout = layout_bars(config, game.bar_values(), config.health_anchor(view));
    // The counters go under the bars where they rest; only the health bar shakes.
    let counters = anchored(
        view,
        Anchor::TopLeft,
        Vec2::ZERO,
        vec2(
            margin,
            layout.bounds().bottom() + config.gap + COUNTER_INSET,
        ),
    );
    let shaken = layout.with_health_offset(hud.feedback.bar_offset(config));
    draw_bars(&shaken, &config.colors);
    let beside = |bar: Rect| vec2(bar.x - 18.0, bar.center().y);
    ui_draw::icon("heart", beside(shaken.empty));
    ui_draw::icon("wisp", beside(shaken.mana_empty));
    ui_draw::icon("coin", vec2(counters.x + 10.0, counters.y + 2.0));
    let counter = hud_run::counter(game);
    let coins = counter.coins.to_string();
    ui_draw::text(&coins, counters.x + 28.0, counters.y + 12.0, 28.0, COIN);
    hud_run::draw_caption(&counter, counters);
    let items = player.collected_items().len();
    if items > 0 {
        let after = counters.x + 28.0 + ui_draw::measure(&coins, 28.0).width + 24.0;
        let text = format!("Items {items}");
        ui_draw::text(&text, after, counters.y + 9.0, 20.0, LIGHTGRAY);
    }

    // Top right: where you are, for a moment after arriving.
    if title_alpha > 0.0 {
        let title = room_title(room.id, room.name.as_deref());
        draw_right(&title, view, margin, 38.0, 28.0, faded(WHITE, title_alpha));
        if room.exits_locked() {
            let note = "Beat the boss to leave";
            draw_right(
                note,
                view,
                margin,
                64.0,
                20.0,
                faded(LIGHTGRAY, title_alpha),
            );
        }
        hud_run::draw_tier(game, view, title_alpha);
    }

    draw_boss_hud(room, view);
    crate::hud_notice::draw_notice(game, view);
    hud_run::draw_start_failure(game, view);
}

/// `color` at `alpha` of its own strength.
pub(crate) fn faded(color: Color, alpha: f32) -> Color {
    Color::new(color.r, color.g, color.b, color.a * alpha)
}

fn draw_right(text: &str, view: Vec2, margin: f32, top: f32, size: f32, color: Color) {
    let width = ui_draw::measure(text, size).width;
    let at = anchored(view, Anchor::TopRight, vec2(width, 0.0), vec2(margin, top));
    ui_draw::text(text, at.x, at.y, size, color);
}

/// A hint near the bottom, above the boss's bar while there is one.
pub fn draw_prompt(line: &str, game: &GameState, view: Vec2) {
    if game.inventory_open() || game.map_open() || game.shop_open() {
        return;
    }
    let lift = if game.testing_room() { 56.0 } else { 30.0 };
    let width = ui_draw::measure(line, 20.0).width;
    let size = vec2(width + 24.0, 28.0);
    let at = anchored(view, Anchor::BottomCenter, size, vec2(0.0, lift));
    let back = Color::new(0.03, 0.025, 0.07, 0.8);
    draw_rectangle(at.x, at.y, size.x, size.y, back);
    ui_draw::text(line, at.x + 12.0, at.y + 21.0, 20.0, WHITE);
}

fn draw_boss_hud(room: &Room, view: Vec2) {
    let Some(boss) = &room.boss_special else {
        return;
    };
    let cue = match boss.active_attack() {
        Some(SpecialAttack::Slam) => "Slam - move out of the red zone!",
        Some(SpecialAttack::Summon) => "Summoning enemies",
        Some(SpecialAttack::Rings) => "Rings - avoid the red circles!",
        None if boss.is_defeated() => "Defeated - collect the coins!",
        None => boss.active_attack_name().unwrap_or("Recovering"),
    };
    let (health, max_health) = (boss.health(), boss.max_health());
    let at = anchored(
        view,
        Anchor::TopCenter,
        BOSS_BAR_SIZE,
        vec2(0.0, BOSS_BAR_TOP),
    );
    let bar = Rect::new(at.x, at.y, BOSS_BAR_SIZE.x, BOSS_BAR_SIZE.y);
    let caption = boss_caption(boss.name(), health, max_health);
    ui_draw::text(&caption, bar.x, bar.y - 8.0, 20.0, WHITE);
    let cue_width = ui_draw::measure(cue, 20.0).width;
    ui_draw::text(
        cue,
        bar.right() - cue_width,
        bar.bottom() + 22.0,
        20.0,
        LIGHTGRAY,
    );
    crate::hud_bars_draw::frame(bar);
    draw_rectangle(
        bar.x,
        bar.y,
        bar.w,
        bar.h,
        Color::from_rgba(34, 14, 24, 255),
    );
    let filled = snap(bar.w * boss_fill(health, max_health));
    draw_rectangle(bar.x, bar.y, filled, bar.h, DANGER);
    draw_rectangle(bar.x, bar.y, filled, 2.0, Color::new(1.0, 1.0, 1.0, 0.35));
}

const BOSS_BAR_SIZE: Vec2 = vec2(360.0, 12.0);
/// Under the health and mana bars, which reach past the left end of the boss bar.
const BOSS_BAR_TOP: f32 = 98.0;

/// Shown while a room is being tested from the editor.
pub fn draw_test_banner(view: Vec2) {
    let text = "TEST ROOM - F2: back to the editor (nothing is saved)";
    let size = 22.0;
    let width = ui_draw::measure(text, size).width;
    let at = anchored(
        view,
        Anchor::BottomCenter,
        vec2(width, 0.0),
        vec2(0.0, 18.0),
    );
    ui_draw::text(text, at.x, at.y, size, Color::from_rgba(255, 214, 120, 255));
}

pub fn draw_inventory(game: &GameState, view: Vec2) {
    draw_rectangle(0.0, 0.0, view.x, view.y, Color::from_rgba(0, 0, 0, 180));
    // The panel is as tall as its content needs; the same layout places the mouse's rows.
    let layout = game.inventory_layout(view);
    let panel = layout.panel;
    draw_rectangle(
        panel.x,
        panel.y,
        panel.w,
        panel.h,
        Color::from_rgba(28, 32, 50, 255),
    );
    draw_rectangle_lines(panel.x, panel.y, panel.w, panel.h, 2.0, GRAY);
    ui_draw::text("Inventory", layout.title.x, layout.title.y, 36.0, WHITE);
    hud_run::draw_inventory_coins(game, &layout);
    let header = layout.items_header;
    ui_draw::text("Collected items", header.x, header.y, 24.0, WHITE);
    let items = game.player().collected_items();
    if items.is_empty() {
        let at = layout.item(0);
        ui_draw::text("No items collected yet", at.x, at.y, 22.0, LIGHTGRAY);
    } else {
        for (index, item) in items.iter().enumerate() {
            let at = layout.item(index);
            ui_draw::text(item.name(), at.x, at.y, 22.0, GOLD);
        }
    }
    draw_charms(game, &layout);
    let hint = if game.owned_charms().is_empty() {
        "Paused  |  I or Esc to return"
    } else {
        "Paused  |  Up/Down, Enter: equip  |  I or Esc to return"
    };
    ui_draw::text(hint, layout.footer.x, layout.footer.y, 22.0, LIGHTGRAY);
}

/// `text` centered in `rect`.
pub(crate) fn draw_text_centered(text: &str, rect: Rect, font_size: u16, color: Color) {
    let width = ui_draw::measure(text, f32::from(font_size)).width;
    ui_draw::text(
        text,
        rect.center().x - width / 2.0,
        centered_baseline(rect.center().y, font_size),
        f32::from(font_size),
        color,
    );
}

/// The baseline that centers a line of text on `center_y`. It is the same for every string at a
/// font size, so a word with descenders (g, j, p) does not sit higher than one without.
pub(crate) fn centered_baseline(center_y: f32, font_size: u16) -> f32 {
    let reference = ui_draw::measure("Ag", f32::from(font_size));
    center_y - reference.height / 2.0 + reference.offset_y
}

pub fn draw_reload_result(
    result: &Result<(), String>,
    failure_title: &str,
    scroll: &mut usize,
    view: Vec2,
) {
    let margin = vec2(16.0, 12.0);
    let Err(error) = result else {
        let size = vec2(view.x - margin.x * 2.0, 36.0);
        let bar = anchored(view, Anchor::BottomLeft, size, margin);
        draw_rectangle(bar.x, bar.y, size.x, size.y, BLACK);
        ui_draw::text("Rooms reloaded", bar.x + 12.0, bar.y + 24.0, 22.0, GREEN);
        return;
    };

    const VISIBLE_LINES: usize = 8;
    const FONT_SIZE: u16 = 18;
    let mut lines = Vec::new();
    for paragraph in error.lines() {
        let mut line = String::new();
        for character in paragraph.chars() {
            line.push(character);
            if ui_draw::measure(&line, f32::from(FONT_SIZE)).width > view.x - 72.0 {
                line.pop();
                lines.push(std::mem::take(&mut line));
                line.push(character);
            }
        }
        lines.push(line);
    }
    let max_scroll = lines.len().saturating_sub(VISIBLE_LINES);
    *scroll = (*scroll as f32 - mouse_wheel().1).clamp(0.0, max_scroll as f32) as usize;
    let panel_size = vec2(view.x - margin.x * 2.0, 248.0);
    let panel = anchored(view, Anchor::BottomLeft, panel_size, margin);
    let (left, top) = (panel.x + 12.0, panel.y);
    draw_rectangle(
        panel.x,
        panel.y,
        panel_size.x,
        panel_size.y,
        Color::from_rgba(28, 12, 18, 245),
    );
    ui_draw::text(failure_title, left, top + 28.0, 22.0, RED);
    for (index, line) in lines.iter().skip(*scroll).take(VISIBLE_LINES).enumerate() {
        ui_draw::text(
            line,
            left,
            top + 56.0 + index as f32 * 22.0,
            FONT_SIZE as f32,
            WHITE,
        );
    }
    let hint = if max_scroll > 0 {
        format!(
            "Mouse wheel: scroll errors ({}/{})",
            *scroll + 1,
            max_scroll + 1
        )
    } else {
        "Fix the files, then press F5 to retry".to_owned()
    };
    ui_draw::text(&hint, left, top + 232.0, 18.0, LIGHTGRAY);
}
