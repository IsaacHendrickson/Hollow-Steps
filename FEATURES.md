# Features

One line per feature (160 characters at most): what; module(s); test file(s). Keep in sync with AGENTS.md. Detail: docs/features-detail.md.

## Player and world

- Walking, gravity, floor and wall collision; `src/player.rs`; `tests/gameplay.rs`
- Room terrain: solid platforms, walls, ceilings; head stops under solids; enemies swept against solids; `src/terrain.rs`; `tests/terrain.rs`
- Terrain hazards: touch hurts and throws the player away from the side touched, up from the top; `src/hazard.rs`; `tests/hazards.rs`, manual
- Hazard looks: Spikes, Lava or Thorns, facing any side, own color; spike rows along walls; `src/hazard_look.rs`; `src/hazard_look/tests.rs`, manual
- Terrain look (drawing only): procedural draw list for solids and boundary, presets, per-room style; `src/terrain_style.rs`; `tests/terrain_style.rs`, manual
- Reach envelope: jump height and gap with no ability, Dash, Double Jump, Wall Jump, on real physics; per-ability interval; `src/reach.rs`; `src/reach/tests.rs`
- Gates: mark what an entrance to an exit needs (Dash, Double Jump, Wall Jump); editor panel; orphans; `src/gates.rs`; `src/dungeon_check/tests/double_jump.rs`
- Check dungeon: unreachable rooms, unopenable locks, unobtainable abilities, traps; editor button; `src/dungeon_check.rs`; `tests/shipped_content.rs`
- Dungeon map data: room `map_cell` (-64..64) or placement by exits; conflicts, one-way links, key numbers; `src/dungeon_map.rs`; `src/dungeon_map/tests.rs`
- Map discovery: rooms seen this run, cleared as a run starts or ends, kept by Save, none in a test room; `src/game/map_link.rs`; `src/game/map_tests.rs`
- Map screen (M, Esc closes): seen rooms named, next rooms empty, one-way arrows, key numbers; `src/hud_map.rs`, `src/dungeon_map/grid.rs`; `src/dungeon_map/grid_tests.rs`, manual
- Map screen rules: freezes the world, shut in editor, test room, pause menu, shop, result; `src/game/map_link.rs`; `src/game/map_screen_tests.rs`
- Map keybind: rebindable Map action (default M), older keybinds files keep M; `src/keybinds.rs`; `src/keybinds/map_tests.rs`
- Editor Map cell row: Auto or X/Y, shows the resolved cell, one undo step; `src/editor_panel/map_panel.rs`; `src/editor_panel/panel_tests/map.rs`
- Editor Dungeon map window: every room and draft, marks clashes, click opens; `src/editor_panel/map_window.rs`; `src/dungeon_map/editor_tests.rs`, manual
- Check dungeon: two rooms with one map cell, naming both; `src/dungeon_check.rs`; `tests/editor_map.rs`, `tests/shipped_content.rs`
- Reach preview: outlines of a jump with no ability and with each ability; reach line after a Player or F4 save; `src/reach/editor.rs`; `tests/reach_editing.rs`
- Fixed 120 Hz step, capped catch-up, edge input on the first tick only; same jump apex at 30/60/144 fps; `src/timestep.rs`; `tests/timestep.rs`
- Follow camera: smoothing, look-ahead, clamped to room bounds plus boundary walls; `src/camera.rs`; `tests/camera_bounds.rs`, manual
- Virtual 960x540 render target, letterboxed window scaling, HUD anchored to it; `src/camera.rs`, `src/hud.rs`; `src/camera.rs` unit tests, manual
- HUD in virtual space: coin icon and counters, fading room name, boss bar with the boss's own name, F5 messages; `src/hud.rs`; `tests/hud_layout.rs`, manual
- Title picture: drawn logo over the sliding cave with the wanderer walking; `src/title_scene.rs`, `src/title_screen.rs`; manual
- Menu look: one set of nine-sliced frames for panels, buttons, rows and selection; `src/nine_slice.rs`, `src/ui_draw.rs`; `src/nine_slice.rs` tests
- Pixel font for player-facing text, from a letter grid built into the program; `src/pixel_font.rs`, `src/ui_draw.rs`; `src/pixel_font.rs` tests
- HUD hints: move, jump, attack near an enemy, heal when hurt, each gone once done; `src/prompts.rs`; `src/prompts.rs` tests
- Health and mana bars: fixed length, anchored, `data/hud.ron` with F5 override, pure layout; `src/hud_bars.rs`; `src/hud_bars/tests.rs`, manual
- Damage feedback on the health bar: lost-segment burst, sine shake, loss carried by `PlayerDamaged`; `src/hud_damage.rs`; `src/hud_damage/tests.rs`, manual
- Variable jump height, coyote time, jump buffering; `src/player.rs`; `tests/jumping.rs`
- Player and enemy-knockback tunables in `data/player.ron` (older files load), validated, staged save, F5 reload; `src/tuning.rs`; `tests/tuning.rs`
- F4 live tuning window: a drag box with range per `player.ron` field, staged Save; `src/tuning_panel.rs`; `tests/tuning.rs`, headless panel tests, manual
- Directional melee swing, cooldown, one hit per enemy per swing; `src/combat.rs`, `src/game.rs`; `tests/combat.rs`
- Up and down nail strikes with pogo, per-direction hitboxes and knockback; `src/combat.rs`; `tests/nail_strikes.rs`, manual
- Gameplay event queue: `GameEvent`s emitted once each, drained by `take_events`; `src/events.rs`; `src/game/event_tests.rs`
- Hit-stop and screen shake from events (sine shake, no randomness); `data/feel.ron` with override; `src/feel.rs`; `src/game/feel_tests.rs`, manual
- Located events: `take_located_events` gives each event the world position it happened at; `src/events.rs`; `src/game/located_event_tests.rs`
- Particles: hit_spark, dust, dash_trail, death_burst from located events, seeded; `src/particles.rs`, `src/effects.rs`; `src/particles/tests.rs`, manual
- Post-process pass: vignette and soft glow under the HUD, data toggle; `src/postfx.rs`, `src/postfx_pass.rs`; `src/postfx/tests.rs`, manual
- Parallax background layers per room (procedural shapes, depth), drawn behind terrain; `src/background.rs`; `tests/background.rs`, manual
- Sound hooks: `data/audio.ron` maps events to sound names and volumes, missing files skipped; `src/sound.rs`; `src/sound/tests.rs`, manual
- Synthesized sounds: `cargo run --example make_sounds` writes the eleven .wav files; `src/sound_synth.rs`; `src/sound_synth/tests.rs`, manual
- Collectible Dash (facing, duration, cooldown, one air dash); `src/item.rs`, `src/player.rs`; `tests/items.rs`
- Collectible Double Jump: one air jump, refilled on landing; tuned in Player panel and F4; `src/player/air_jump.rs`; `src/player/air_jump_tests.rs`
- Collectible Wall Jump: slide down a wall, kick off it; four numbers in Player panel and F4; `src/player/wall_jump.rs`; `src/player/wall_jump_tests.rs`
- Player health, invincibility, respawn; `src/health.rs`; `tests/enemies.rs`
- Health and damage scale: values are ten times the old whole hit (`HIT_DAMAGE` 10, `MAX_HEALTH` 50), stored as `u16`; `src/health.rs`; `tests/damage_scale.rs`
- Player vitals: trailing health bar, regain on sword hits, mana from kills, hold-to-heal; `data/vitals.ron`; `src/vitals.rs`; `src/vitals/tests.rs`, manual
- Charms: `data/charms.ron` rules (mana-budget equip, effects layered on base stats); `src/charms.rs`; `src/charms/tests.rs`, `src/game/charm_tests.rs`, manual
- Charm bars: bars keep their length and show charm capacity as an extension or a locked end beside the base; `src/hud_bars.rs`; `src/hud_bars/tests.rs`, manual
- Inventory charm menu: owned charms with swatch, cost, effect; equip by keys or mouse; `src/charm_menu.rs`; `src/charm_menu/tests.rs`, manual
- Charm effects: Mana per kill, Heal speed, Invincibility, Max mana join the first three; capped, in both editors; `src/charms.rs`; `src/charms/tests.rs`
- Shipped finds and shop: five more charms (not owned at start), three more upgrade lines for the new effects; `assets/charms.ron`; `tests/shipped_content.rs`
- Inventory max mana line counts Max mana bonuses before and after a toggle; `src/game/charm_link.rs`; `src/game/charm_menu_tests.rs`, manual
- Grounded item pickup, persistent session inventory; `src/item.rs`; `tests/items.rs`, `tests/rooms.rs`
- Taken items stay gone after an editor Save (per run; a moved item is new; not in test rooms); `src/game/world_items.rs`; `src/game/item_tests.rs`, manual
- Coin pickups, persistent session balance; `src/coin.rs`; `src/coin.rs` unit tests
- Inventory screen with paused gameplay; `src/game.rs`, `src/main.rs`; `src/game.rs` unit tests, manual
- Pause menu: Escape opens it, the world stands still, Unpause / Settings / Exit by keys and mouse; `src/pause_menu.rs`; `src/pause_menu/tests.rs`, manual
- Keybinds: Settings rebinds each action with a primary and alternate key, saved to a file; `src/keybinds.rs`; `src/keybinds/tests.rs`, manual
- Settings file: `settings.ron` holds volume, fullscreen and shake 0-100, staged save, bad file kept as `.bak`; `src/settings.rs`; `src/settings/tests.rs`
- Volume scales every sound cue; shake percent only the camera shake, not hit-stop; `src/game/settings_link.rs`; `src/game/settings_tests.rs`
- Settings screen: Volume and Screen shake sliders, Fullscreen toggle, saved on leave; `src/pause_menu.rs`; `src/game/settings_screen_tests.rs`
- Title screen: Play, Settings, Quit, world still behind it; pause Exit abandons a run and returns to it; `src/title_menu.rs`; `src/game/title_tests.rs`, manual
- Three rooms, directional exits, spawns, persistent contents; `src/room.rs`; `tests/rooms.rs`
- Keyboard controls, world rendering, melee visual, health bars; `src/main.rs`; manual
- F5 atomic reload of rooms and definitions with scrollable errors; `src/game.rs`, `src/room.rs`; `tests/reloading.rs`
- Assets folder from `HOLLOW_STEPS_ASSETS`, then next to the executable, then the source tree; `src/assets.rs`; `src/assets.rs` unit tests
- Startup load errors shown on screen (F5 retries) instead of a panic; `src/startup.rs`, `src/game.rs`; `tests/startup.rs`, manual
- Current room kept as a stored index, recomputed when a save rebuilds the room list; `src/game.rs`; `tests/startup.rs`

## Enemies and attacks

- Enemy patrol, chase, contact damage, health, knockback, death; `src/enemy.rs`; `tests/enemies.rs`
- Enemy dying state: stays `death_secs`, flashing and fading, no damage or hits, then removed; `src/enemy/death.rs`; `tests/enemy_death.rs`, manual
- Flying enemies: `movement` Ground or Flying (hover, bob, wing flap), no gravity or terrain; `src/enemy/movement.rs`, `src/enemy/flap.rs`; `tests/flying.rs`
- Hitbox and visual size apart: `size` is the hitbox, optional `visual_size` the drawn box; `src/visual_box.rs`; `tests/visual_size.rs`, manual
- RON enemy definitions and placements, sequential actions, conditional transitions, validation; `src/behavior.rs`; `tests/behavior.rs`, `tests/definitions.rs`
- Shared lunge, jump, slam, projectile fan, radial blast, warning and recovery actions; `src/enemy_attack/`, `src/behavior/`; `tests/attack_actions.rs`
- Lunge samples player direction once, suspends gravity, stops at walls, keeps authored trajectories; `src/enemy_attack/runtime.rs`; `tests/attack_actions.rs`
- Rect/circle attack boxes, immunity-gated damage and knockback; `src/enemy_attack/attack_box.rs`, `src/player.rs`; `tests/attack_actions.rs`
- One hit per tick: strongest of enemy contact/blast/attack and boss action/contact damage; `src/damage.rs`, `src/game.rs`; `src/damage.rs` unit tests
- Jump-to-player, hover, slam, random area blasts with arena clamping and editor parameters; `src/action_runtime/movement.rs`; `tests/arena_actions.rs`
- Warning tint strength (0.25) and 30% AttackBox outline; `src/enemy_attack/options.rs`, `src/body_draw.rs`; `tests/attack_actions.rs`
- Compile-time guard keeping hitbox/attack motion independent of body state; `src/enemy_attack/`; `tests/pose_geometry.rs`

## Bosses

- Arena exits stay locked while the boss lives and open on defeat, kept through respawn and room travel; `src/boss_special.rs`; `tests/boss_special.rs`
- Arena boss cycling Slam, Summon, Rings with summons, death coins, drawing; `src/boss_special.rs`; `tests/boss_special.rs`
- RON boss definitions and placements, cycle/seeded random selection, ordered actions; `src/boss_definition.rs`, `src/boss_special.rs`; `tests/boss_data.rs`
- Boss editor: placement, drag, delete, ordered attacks/actions, staged saves with renames; `src/boss_editor.rs`; `tests/boss_editor.rs`
- Boss body: optional `body` in the boss RON, hurt flash, warning tint, death fade, poses; `src/boss_special/body_link.rs`; `tests/boss_body.rs`, manual
- Second boss, the Cinder Hound (80 health, three telegraphed attacks, animal body): `assets/bosses/cinder_hound.ron`; `tests/shipped_content.rs`

## Bodies and poses

- RON humanoid/bird/animal body templates, palettes, scale, point maps, mirroring, box fallback; `src/body/template.rs`, `src/body_draw.rs`; `tests/bodies.rs`
- Damped point following, idle motion, per-point springs, F5 motion preservation; `src/body/`, `data/body_motion_defaults.ron`; `tests/body_motion.rs`
- Charger/Hopper/Shooter use distinct bodies, palettes, scales; `assets/entities/`; `tests/shipped_content.rs`, `tests/bodies.rs`
- Semantic pose assets and per-template point mapping; `src/pose.rs`; `tests/poses.rs`
- Attack phase pose commands with spring target cleanup; `src/behavior/action_info.rs`, `src/action_runtime/poses.rs`, `src/enemy_attack/runtime.rs`; `tests/poses.rs`
- Telegraph-derived critically damped pose springs, blend ratio, strike stiffness, shot recoil; `src/pose.rs`, `data/pose_defaults.ron`; `tests/poses.rs`
- Eight authored poses, attack bindings, timed hurt pose and white flash; `assets/poses/`, `src/body/instance.rs`; `tests/poses.rs`
- Player body: a hooded wanderer with idle, run, jump and attack poses; the hitbox is unchanged; `src/player_body.rs`; `tests/player_body.rs`, manual
- Pose catalog/binding validation shared by load and staged saves; F5 reloads poses; `src/pose.rs`; `tests/poses.rs`, `tests/reloading.rs`
- Fixture-only pose regression suite (semantics, lifecycle, facing, hurt timing, hot reload); `tests/poses.rs`, `tests/fixtures/`
- F3 body debug overlay (dots, lines, hitboxes, nearest-point labels); `src/body_debug.rs`, `src/body_draw.rs`; `tests/body_debug.rs`, manual
- F3 legend shows nearest body's current pose; `src/body_debug.rs`; `tests/body_debug.rs`, manual

## Sprites and backdrop

- Pixel sprites for the player, enemies, bosses, slash and shots; sheets built from text; `src/sprite.rs`, `src/sprite_draw.rs`; `tests/shipped_content.rs`, manual
- Prop sprites: stall, doors, exits, hazards, switches, barriers, walls, platforms, health bars; `src/scene_exits.rs`, `scene_puzzles`; their tests
- Animation follows death, hurt, pose, warning, movement and the player's actions; `src/sprite/anim.rs`, `src/scene_actors.rs`; `src/sprite/anim/tests.rs`, manual
- Pickup sprites (coin, shard, ability items, numbered keys, one icon per charm) that bob, glint and burst when taken; `src/scene_pickups.rs`; its tests, `tests/shipped_content.rs`
- Editor Sprite sheet list in Body visual; shapes are drawn without a sheet; `src/editor_panel/body_visual.rs`; `src/editor_panel/panel_tests/entity.rs`
- Sky gradient and layer colors per terrain preset, in `data/scene_look.ron`; `src/scene_look.rs`; `src/scene_look/tests.rs`, manual

## Room and definition editor

- F2 paused room editor: placement, move, delete, entity list, spawn/exit editing, atomic RON saves, custom rooms; `src/editor.rs`; `tests/editor.rs`
- Entity/behavior side panel, state/link editing, shared-name updates, staged RON saves; `src/definition_editor/`; `tests/definition_editor.rs`
- Responsive scrollable panel, pinned Save, ordered action/transition rows, type catalogs, RON editing; `src/editor_panel.rs`; `tests/definition_editor.rs`
- Save conflict detection, full validation, LF writes, recoverable staging, repeat renames; `src/definition_editor/plan.rs`; `tests/definition_editor.rs`
- Searchable lists with stable selection, Unicode prefix-first matching, counts, management buttons; `src/search.rs`; `tests/definition_editor.rs`
- Patrol handles, exit/arrival deletion, item catalog, no-exit warnings, transactional saves, Windows-safe names; `src/editor.rs`; `tests/editor.rs`
- egui panel: collapsing sections, filtered dropdowns, tooltip truncation, solid scrollbars, canvas input capture; `src/editor_panel.rs`; headless tests, manual
- Editor canvas view: wheel zoom, middle-drag or Space+drag pan, Home reset, grid with snap; `src/editor_view.rs`; `tests/editor_view.rs`, manual
- Room size section (x, y, width, height, floor_y); a change leaving contents outside is refused; `src/room_size.rs`; `tests/room_size.rs`
- Room names: Room name box, 1-32 chars, unique ignoring case, New room asks first; `src/room_name.rs`; `tests/room_names.rs`, `tests/new_room.rs`, manual
- Room file names: only `room_<number>.ron` without leading zeros loads; a bad name errors with the fix; `src/editor_files.rs`; `tests/room_file_names.rs`
- Room order: custom rooms listed by id (room_2 before room_10), at start-up and after Save; `src/editor_files.rs`; `tests/room_order.rs`
- Door exits: Up in front of a door on the ground travels, "Up: enter" prompt; `src/game/world_doors.rs`, `src/door_exit.rs`; `src/game/door_tests.rs`, manual
- Doors in the editor: Add door (and link), drag, width and height; `src/editor_panel/door_panel.rs`; `src/door_exit/tests.rs`, `tests/door_exits.rs`, manual
- Abilities and keys as run state; Keys 1-8 open locked exits; editor Locked by; `src/exit_lock.rs`, `src/ability.rs`; `src/game/world_locks/tests.rs`, manual
- Linked exits: pick or create room B, connect an exit one-way or two-way, nothing written until Save; `src/exit_link.rs`; `tests/exit_link.rs`, manual
- Arrival editing in place: other rooms' arrivals into this room drawn and draggable; `src/editor_inbound.rs`; `tests/exit_arrival_editing.rs`, manual
- A Bottom exit's arrival rests beside or over it, never hanging above it (it bounced the player back); `src/exit_arrival.rs`; `tests/vertical_arrival.rs`
- Unsaved-changes guard: closing the editor, Open room, New room ask Save / Discard / Cancel when dirty; `src/editor_guard.rs`; `tests/editor_guard.rs`, manual
- Room look in the editor: Room look section edits `layout.terrain_style` with a preview; `src/editor_look.rs`; `tests/editor_look.rs`, manual
- Room undo/redo: buttons and Ctrl+Z / Ctrl+Y over room edits, a drag is one step, 100 steps; `src/editor_history.rs`; `tests/editor_history.rs`, manual
- Test room: button and F6 play the unsaved draft from its spawn, F2 returns, nothing written; `src/game/test_room.rs`; `tests/test_room.rs`, manual
- Hazards in the editor: Add hazard, drag, size, damage, knockback, shape, facing, color, undo; `src/editor_hazard.rs`; `tests/hazards.rs`, manual
- Breakable walls: solid until the nail hits them N times (1-9), one hit per swing, no pogo; `src/puzzle.rs`; `src/game/puzzle_play_tests.rs`, manual
- Switches and barriers: the nail turns a numbered switch on for the run and its barrier opens; `src/puzzle.rs`; `src/game/world_puzzles/tests.rs`, manual
- Puzzle pieces in the editor: add, drag, size, hits, numbers, delete, undo, Test room, Save; `src/editor_puzzle.rs`; `src/game/puzzle_editor_tests.rs`, manual
- Crumbling platforms: solid until stood on, gone after a delay, then back; `src/crumble.rs`; `src/game/world_crumbles/tests.rs`, manual
- Crumbling platform editing: add, drag, size, times, delete, undo, Save; `src/editor_crumble.rs`; `src/game/world_crumbles/editor_tests.rs`, manual
- Crumbling platforms in the preview (`:`) and path replay; `tests/support/path/replay.rs`; `tests/crumble_path.rs`
- Moving platforms: back and forth on a path, carry and push the player, never crush; `src/moving.rs`; `src/moving/tests.rs`, manual
- Moving platform editing: add, drag, far end, size, speed, pause, delete, mirror; `src/editor_moving.rs`; `src/editor_moving/tests.rs`, manual
- Moving platforms in the preview (`M`) and path replay; `tests/support/path/replay.rs`; `tests/moving_path.rs`
- Editor tools: Select, Place, Terrain, Erase (V, P, T, E), grid-snapped solids with handles; `src/editor_terrain.rs`; `tests/editor_terrain.rs`, manual
- Behavior presets (Patrol, Chaser, Charger, Skittish, Stationary), searchable creation, usage warnings, Key values; `src/preset.rs`; `tests/presets.rs`
- Player stats in the editor: Player panel with every `player.ron` number, validated, staged Save; `src/player_panel.rs`; `tests/player_editor.rs`, manual
- Max mana guard: a vitals Save (Player panel, F4, Save all) below a saved charm's cost is refused; `src/player_editor.rs`; `tests/max_mana_guard.rs`, manual
- Player look in the editor: Look section edits `player_body.ron` with a spawn-point preview; `src/player_look_editor.rs`; `tests/player_look.rs`, manual
- Playing and undoing the edited player: Test room plays unsaved stats and look, own undo; `src/player_history.rs`; `tests/player_test_room.rs`, manual
- Charm editor panel: every charm with every `charms.ron` field, validated, staged Save; `src/charm_panel.rs`; `tests/charm_editor.rs`, manual
- Charm editing in the session: unsaved Charms in the guard, Test room, own undo/redo; `src/charm_history.rs`; `tests/charm_unsaved.rs`, manual
- Upgrade editor panel: every upgrade with every `upgrades.ron` field, validated, staged Save, max totals; `src/upgrade_panel.rs`; `tests/upgrade_editor.rs`, manual
- Upgrade editing in the session: unsaved Upgrades in the guard, Test room, own undo/redo; `src/snapshot_history.rs`; `tests/upgrade_test_room.rs`, manual
- Charms in rooms: `layout.charms`, placed in the editor, picked up once, owned for the run; `src/room_charms.rs`; `tests/world_charms.rs`, manual
- Player health, damage and mana in the editor: `max_health`, sword damage, vitals; `src/player_editor.rs`; `tests/player_stats.rs`, manual
- Blank-enemy creation and behavior assignment, editable Skittish distances/speed; `src/definition_editor/entities.rs`, `src/behavior/`; `tests/presets.rs`
- Catalog-backed pose dropdowns for attack phases in rows and Key values; `src/editor_panel/widgets.rs`; `tests/poses.rs`
- Body, pose, spring, hurt, blend and tint values all have data, validation, editor controls; `src/body/`, `src/pose.rs`, `data/`; `tests/poses.rs`

## Hub and runs

- Profile: coins, tier and clears kept in `profile.ron` (config folder), staged save, bad file kept as `.bak`; `src/profile.rs`; `src/profile/tests.rs`
- Run rules: `data/run.ron` (hub, start and final boss room, coin share), outcomes, banking, saturating; `src/run.rs`; `src/run/tests.rs`
- Run loop: hub exit starts a run; death, final boss or Abandon ends it; frozen result, Enter returns; `src/game/run_link.rs`; `src/game/run_tests.rs`
- Pause menu in a run: Abandon run with confirm (Keep playing default, Esc back); `src/pause_menu.rs`; `src/pause_menu/run_tests.rs`, `src/game/run_pause_tests.rs`
- Result screen and counters: text, layout, HUD and inventory captions; `src/run/screen.rs`, `src/hud_run.rs`; `src/run/screen/tests.rs`, manual
- Shipped hub and shop (`assets/run.ron`); F4 Run (debug): Coins, tier, Reset; `src/tuning_panel/run.rs`; `run/tests.rs`, `tests/shipped_content.rs`
- Run loop edges: profile save and bad file, test-room sandbox, editor moves, no hub; `src/game/run_link.rs`; `src/game/run_profile_tests.rs`
- Permanent upgrades: levels bought and saved in the profile, layered on stats; `src/upgrades.rs`; `src/upgrades/tests.rs`, `src/game/upgrade_tests.rs`
- Upgrade shop: Up at the hub stall opens it, buy levels with banked coins; `src/shop_menu.rs`; `src/shop_menu/tests.rs`, `src/game/shop_tests.rs`
- Difficulty rules: per-tier percents in `data/difficulty.ron`, cap, `scale(tier)`; `src/difficulty.rs`; `src/difficulty/tests.rs`, `tests/shipped_content.rs`
- Tier on a run: enemy/boss health scaled at run start and kept on F5/Save; `src/game/tier_link.rs`, `src/enemy/tier.rs`; `src/game/tier_tests.rs`
- Tier damage: `DamageResolver::gather_scaled` scales enemy and boss hits (contact, actions, attacks, blasts); `src/damage/tier.rs`; `src/damage/tier/tests.rs`
- Tier coins: a run's coins scaled before banking, result line "Tier N bonus: +X%"; `src/run/bonus.rs`; `src/run/bonus/tests.rs`, `src/game/tier_tests.rs`
- Min tier on enemy/boss placements: out of play below it, kept by editor and Save; `src/game/tier_link.rs`; `tests/min_tier.rs`, `src/game/min_tier_tests.rs`
- A boss in a non-final room locks its exits until it falls and never clears the run; min_tier 1 hides it at tier 0; `src/game/mini_boss_tests.rs`
- Editor Min tier field (0-99), one undo step; `src/editor_min_tier.rs`, `src/editor_panel/min_tier_field.rs`; `editor_panel/min_tier_field/tests.rs`
- F4 Difficulty section: six numbers, read-out, Save writes difficulty.ron; `src/tuning_panel/difficulty.rs`; `difficulty/tests.rs`, `difficulty/draw_tests.rs`
- Rules set in F4 apply at the next run only, saved staged; HUD "Tier N"; `src/game/tier_link.rs`, `src/run/screen.rs`; `src/game/difficulty_tests.rs`

## Run seed and variety

- Run seed: `SeedSource` (SplitMix64, clock at start-up), `stream(seed, label, key)`, 16-hex `format_seed`/`parse_seed`; `src/seed.rs`; `src/seed/tests.rs`
- A run takes a seed at start (can be fixed), kept to the result screen, none in hub or test room, not saved; `src/game/seed_link.rs`; `src/game/seed_tests.rs`
- Result screen's last line `Seed: <16 hex>`, after the tier line, dimmer; `src/run/seed_line.rs`; `src/run/seed_line/tests.rs`
- F4 Run (debug) Seed row: Fixed seed box, hex text box (bad text refused, old seed kept), seed label; `src/tuning_panel/run/seed.rs`; `run/seed/*tests.rs`
- Optional placements: enemy `group` (1-9, one member stays) and `chance` (0-100, default 100); a run's seed decides; `src/variety.rs`; `src/variety/tests.rs`
- Only a run's rooms are thinned, min tier first: not the hub, test room, loaders or Save; F5 keeps the picks; `src/game/tier_link.rs`; `game/variety_tests.rs`
- Editor Group (None box, 1-9 drag) and Chance % rows under Min tier, one undo step each; `src/editor_panel/variety_fields.rs`; `src/editor_variety.rs`
- Player is left-right symmetric, proved on the real `Player` (run, jump, air jump, dash, swing) against a mirror; `tests/flip.rs`
- A room seen in a mirror: layout, patrols, boss, exits, gates, map cell; arrivals into flipped rooms; `src/mirror.rs`; `src/mirror/tests/`
- `variety.ron` `flip_percent` (0-100; shipped 50): chance a run flips; `src/variety/flip.rs`; `src/variety/flip/tests.rs`; `tests/shipped_content.rs`
- A run decides its flip at start from its seed; F4 Flip next run: Auto/Never/Always; `src/game/flip_link.rs`; `src/tuning_panel/run/flip.rs`
- A flipped run builds every room but the hub from mirrored documents; plain loaders and the editor unchanged; `src/mirror/source.rs`; `src/game/world_load.rs`
- Flipped run: hub exit arrives at the mirrored spot, F5 keeps the flip, Continue is unflipped; `src/game/flip_link.rs`; `flip_link/play_tests.rs`
- F2 and Open room refuse in a flipped run, saying how out; hub, unflipped runs and the test room are unaffected; `src/game/flip_link.rs`
- Room `flippable` mark (editor Seed flip box, undo, absent = no); a run's seed mirrors each marked room 50/50; `src/editor_panel/flippable_field.rs`
- `variety.ron` `room_flip_percent` (default 50) and F4 Flip rooms next run; hub never mirrored; `src/variety/room_flip.rs`; `room_flip_tests.rs`
- Rooms mirrored alone or with the dungeon (xor); map cell follows the dungeon; run closes the editor; `src/mirror/source.rs`; `game/flip_link/room_tests.rs`
- `variety.ron` `generator`: enabled, rooms, spine, keys, mirror_percent, attempts; optional, validated; `src/variety/generator.rs`; `generator/tests.rs`
- `generator.charms` (0 to 8, default 0 to 0, validated, names the field); `src/variety/generator.rs`; `generator/tests.rs`
- Dungeon generator: `generate(pieces, hub, config, rules, seed)` makes a `DungeonPlan` the checker passes; `src/dungeon_gen.rs`; `tests/dungeon_generator.rs`
- Generator rules 1-11 checked on every plan, `GenError` for a pool that cannot work; `tests/support/plan_rules.rs`, `pieces.rs`; `docs/dungeon-gen.md`
- `generate_with_charms` lays distinct charms in Charm slots (not the hub), `charms.min` kept; `src/dungeon_gen/charms.rs`; `tests/dungeon_charms.rs`
- `side_lock_percent` locks side branches that hold a key or charm; 0 leaves plans as before; `dungeon_gen/side_locks.rs`; `tests/dungeon_side_locks.rs`
- A side door shows its `Key N` in Preview and on the map, refuses without it, leads to a reward; `generate_tests/side_lock_tests.rs`
- No charm ids or `charms` 0 to 0: `generate` makes the same plan as before; `NotEnoughCharmSlots` says so; `tests/dungeon_charms.rs`
- A run can play a generated dungeon: the hub plus a plan's rooms, built from the piece files; `src/game/generate_link.rs`; `world_load/generated.rs`
- A generated run lays the charms not owned at the start; found once, owned, gone with the run; `world_load/generated.rs`; `generate_tests/charm_tests.rs`
- Shipped Charm slots on `room_102`, `room_106`, `room_107`; reach proven from every port; `tests/shipped_content/pieces_charm_slots.rs`
- The shipped pool lays charms in seeds 0 to 99 with Check dungeon clean; `tests/shipped_content.rs`
- Generated run: hub exit lands at the start room, the Boss piece clears it, F5 and Continue behave; `src/game/generate_tests.rs`
- A generated run that cannot start says `Could not start the run: <reason>`, stays in the hub and uses no seed; `src/game/generate_link.rs`
- The hub shows why a run did not start (box at top center) until the next start or F4 choice; `src/hud_run.rs`; `src/game/generate_tests/more_tests.rs`
- F4 Generate next run: Auto (rules decide) / Never (fixed dungeon) / Always (generate or fail); `src/tuning_panel/run/generate.rs`; `variety/generator.rs`
- F2 and Open room refuse during a generated run, saying how out; hub, Never runs and the test room are unaffected; `src/game/generate_link.rs`
- Pause menu shows `Seed <hex>` in the corner during a run, the text the F4 and preview seed boxes read back; `src/pause_menu/seed.rs`
- Editor Preview generated dungeon: seed box, Roll next, map by piece names with `Key N` on locks, key and ability list; `src/dungeon_preview.rs`
- The preview lists each charm laid and its room, from the same ids a run uses; `src/dungeon_preview.rs`; `tests/dungeon_preview_charms.rs`
- The preview is read-only, plans from unsaved drafts and shows the `GenError` text when there is none; `editor_panel/preview_window.rs`
- Dungeon map window and preview tag a locked exit with its key number; `src/editor_panel/map_window.rs`; `editor_panel/panel_tests/preview.rs`
- Shipped variety rules load; the shipped pool (Start, Boss, rooms.min pieces) builds clean plans for seeds 0-99, `enabled` or not; `tests/shipped_content.rs`
- A shipped run is generated: `variety.ron` has `generator.enabled: true`; Auto generates, Never plays the fixed rooms; `tests/shipped_content.rs`

## Dungeon pieces

- A room can be a dungeon piece (Start, Middle, Boss; weight 1-10) with up to 8 pickup slots (Key, Ability, Any); `src/piece.rs`; `piece/tests.rs`
- Slots must be finite, inside, off solids and apart; Room and `from_room` carry mark and slots, the mirror flips slots; `src/piece.rs`; `src/mirror.rs`
- Dungeon piece section: This room is a piece box, Role, Weight 1-10; one undo step each; `src/editor_panel/piece_panel.rs`; `piece_panel/tests.rs`
- Add pickup slot, drag, Kind dropdown, Delete; a dashed teal ring with K, A or ? marks it; `src/editor_piece.rs`; `src/editor_visuals/slot_mark.rs`
- Mark and slots survive Save and reload; unmarking keeps the slots; the Test room shows no slot as a pickup; the unsaved guard asks; `tests/pieces_editing.rs`
- Check dungeon runs the six pool rules on the pieces and no piece is "unreachable"; no piece, no new problem; `src/piece/check.rs`; `tests/pieces_check.rs`
- Charm slot kind: `SlotKind::Charm` (C) holds no key or ability; Any stays key or ability; editor offers and draws it; `src/piece.rs`; `piece/tests.rs`

## Tests and CI

- Fixture-based tests; only `tests/shipped_content.rs` reads `assets/` (load and validate); `tests/fixtures/`, `tests/support/mod.rs`
- CI: fmt, test, Clippy on Linux and Windows for PRs and `main`; `.github/workflows/ci.yml`
- MIT `LICENSE` and a minimum Rust version (`rust-version` in `Cargo.toml`, named in the README); no test
- Room preview: a room as text with the real reach ruler, a table and a legend; `src/room_preview.rs`; `tests/room_preview.rs`, `tests/shipped_content.rs`
- Screenshots: `--shot` pictures a screen or room without touching config; `src/shot.rs`, `tools/shots.sh`; `src/game/shot_link.rs` tests
- Path replay: an input script on the real Player in a room: reaches, blocked, needs an ability or key; `tests/support/path.rs`; `tests/path_replay.rs`
- Designed start-pool pieces `room_109` First Steps, `room_110` First Spikes, `room_111` Ash Court; path scripts for each; `assets/rooms/`; `tests/shipped_content/pieces_start_pool.rs`
- Designed corridor pieces `room_112` Long Drop, `room_113` The Watched Ledge, `room_114` Low Roof; `tests/shipped_content/pieces_corridors.rs`
- Side-room pieces `room_115` Hatch Hall, `room_116` Spike Cellar, `room_117` Quiet Alcove; `tests/shipped_content/pieces_side_rooms.rs`, `pieces_spike_cellar.rs`, `pieces_quiet_alcove.rs`
- Gate piece `room_118` Wide Gap: a Dash-only gap marked both ways; `tests/shipped_content/pieces_gates.rs`
- Gate piece `room_119` High Ledge: a ledge only a Double Jump reaches, one gate up, a free drop back; `tests/shipped_content/pieces_gates.rs`
- Puzzle piece `room_120` Barrier Yard: a switch in a barrier column, struck from a shelf on each side; `tests/shipped_content/pieces_barrier_yard.rs`
- Mini-boss piece `room_121` Cinder Den: the Cinder Hound from tier 1 holds both exits, a Charm slot on the dais; `tests/shipped_content/pieces_cinder_den.rs`
- Enemy Swooper: climbs over you, warns, dives where you were, skims back to its perch; `assets/behaviors/Swooper.ron`; `tests/enemy_swooper.rs`
- Piece `room_122` Swoop Gallery: the Swooper over a sunken court, coin ledges over both stairs; `tests/shipped_content/pieces_swoop_gallery.rs`
- Enemy Brute: slow patrol, long warning, a hard slam around itself, then an opening; `assets/behaviors/Brute.ron`; `tests/enemy_brute.rs`
- Piece `room_123` Brute Hall: the Brute from tier 1 between two plinths, a fair empty hall at tier 0; `tests/shipped_content/pieces_brute_hall.rs`
- Enemy Spitter (floor and perched): winds up, one slow level shot, own rhythms; `assets/behaviors/Spitter*.ron`; `tests/enemy_spitter.rs`
- Piece `room_124` Spitter Run: two Spitters at two heights and rhythms, coin ledges; `tests/shipped_content/pieces_spitter_run.rs`
- A boss in a non-Boss piece (a mini-boss) is out of play at tier 0; checked in `tests/shipped_content.rs`; see `docs/boss-architecture.md`
- Gate sweep: a family of jump scripts proves a gate holds at max move speed buffs, or is not covered; `tests/support/path/sweep.rs`; `tests/gate_sweep.rs`
- Gates at max buffs: every gate of the shipped pieces checked by the sweep at maximum move speed; `tests/shipped_content/gates_at_max_buffs.rs`
- `generator.loops` adds two-way links between far rooms, never past a lock or gate; 0 leaves plans as before; `tests/dungeon_loops.rs`
- A generated run's loop is walked both ways and drawn two-way on the map and preview; `generate_tests/loop_tests.rs`
- Terrain tile set per preset, clipped to solids, same every load, recolored by room overrides, shown on the editor canvas; `src/terrain_tiles.rs`; `src/terrain_tiles/tests.rs`
- Tileable theme layers per terrain preset and the hub, landmark sprites in room layers, both mirrored in flipped rooms; `src/backdrop_draw.rs`, `src/background.rs`; `tests/background.rs`
- Plant and hanging-rock strips off terrain, soft lights with an off switch in `scene_look.ron`; `src/terrain_tiles.rs`, `src/scene_look.rs`; their tests
- Pixel-art warnings, blasts, boss rings and landing marks, exactly over the hit area; `src/danger_look.rs`, `src/scene_danger.rs`; `danger_look` tests
- Pixel-square particles, dash afterimages and a red screen edge when hurt; `src/juice.rs`, `src/effects.rs`, `src/screen_juice.rs`; `juice` tests
- Fade into rooms, boss name and "falls" cards, death and victory moments before the result panel; `src/juice.rs`, `src/presentation.rs`; `juice` tests
- Reduce flashing setting: steady warnings and hurt tints, no flashes; `src/settings.rs`, `src/scene_actors.rs`; `src/settings/tests.rs`
