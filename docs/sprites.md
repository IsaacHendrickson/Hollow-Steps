# Sprites and backdrops

The look itself is `docs/art-direction.md`. This is how it is drawn.

## Sheets

- Source: `assets/sprite_src/<name>.ron`: `size` (the canvas in art pixels), `anchor` (the pixel
  that lands on the bottom center of the hitbox), `palette` (letter to `rrggbb` or `rrggbbaa`;
  `.` is empty) and `animations` (`ms` per frame, `loops`, `frames` as rows of letters).
- Built: `assets/sprites/<name>.png` and `.ron`. After changing a source run
  `cargo run --example make_sprites`; it also writes enlarged contact sheets to `shots/`.
  `tests/shipped_content.rs` fails when a built sheet is out of date.
- The shipped sources were written by `python3 tools/draw_sprites.py` (shapes in
  `tools/sprites/`). Running it again **overwrites** them, so after editing a source by hand,
  either stop using the script for that sheet or make the change in the script instead.

## Interface sheets

`python3 tools/draw_ui.py` writes `font`, `icons`, `frames` and `logo` (then run `make_sprites`). They are built
into the program from `assets/sprite_src/`, so a change needs a rebuild, not F5.

## Who draws from which sheet

- A body names its sheet with `sprite: Some("<name>")` (editor: Body visual > Sprite sheet). The
  body still runs poses and the hurt flash; its shapes are drawn only without a sheet. The
  canvas of the room editor still shows the shapes.
- `slash` (`forward`, `up`, `down`) is stretched over the swing's real hit area. `projectile`
  has `fly`, tinted with the attack's color, and `core`, drawn white over it.

Pickups (`src/scene_pickups.rs`): `coin` (`idle`, the spin), `items` (one animation per item,
`key1` to `key8`), `charms` (one per charm id; `other` for a charm without one), `glint` and
`burst` (white, tinted by the game). They bob and glint in the picture only; a burst starts
where something stopped lying since the last frame.

Props: `shop`, `switch`, `wall`, `crack`, `crumble`, `mover`, `barrier`, `grate` and the hazards
`spikes`, `thorns`, `lava` (from `tools/sprites/props.py`). `src/scene_tiles.rs` tiles them over a
room's rectangle, cut off at its edges and never stretched. `_tint` animations are white and take
a color (a switch's, a hazard's). Doors and exit light are flat rectangles (`src/scene_exits.rs`).
The room editor's canvas still shows the plain shapes.

## Which animation shows

Enemies and bosses, first match wins (`src/sprite/anim.rs`): `death` (spread over the death
timer), `hurt`, the pose the behavior holds (`windup`, `leap`, ...), a strike pose just played,
`windup` for a warning without a pose, `move`, `idle`. A missing animation falls through.

Player: `hurt`, `attack_forward` / `attack_up` / `attack_down` (spread over the swing), `dash`
(over the dash), `heal`, `wall_slide`, `jump`, `fall`, `run`, `idle`.

## Backdrop and tuning

`data/scene_look.ron` (an `assets/scene_look.ron` replaces it whole; F5 reads it again): the
sky gradient and layer colors per terrain preset, how strongly a warning tints a sprite and when
a death starts to fade. Solid background layers move toward the preset's colors; see-through
ones (light, fog) keep their own.
