## Boss architecture

Boss definitions are strict RON files in `assets/bosses/`. Rooms reference the
definition's `name`, just like enemy placements:

```ron
(enemies: [], boss: Some((definition: "Ash Warden", position: (560.0, 436.0))))
```

Omitting `boss` leaves the room without a boss. Positions are body centers and
must fit within the room. A definition contains all encounter settings:

```ron
(
    name: "Ash Warden", health: 1000, size: (48.0, 48.0), contact_damage: 0,
    selection: cycle, pause_seconds: 3.0,
    attacks: [
        (name: "Slam", actions: [
            glide_to_player(speed: 1000.0, above_floor: 180.0),
            telegraph(seconds: 0.5),
            glide_to_floor(speed: 1000.0),
            damage_target(radius: 56.0, damage: 10),
        ]),
    ],
)
```

`size` is the boss's hitbox (contact damage, being hit). An optional `visual_size: Some((w, h))` (each
side 1 to 2000 px, left out of saved files when unset) is the size of the box it is drawn in; the two
boxes share a horizontal center and a bottom edge, so a taller picture rises above the hitbox.

`selection` is `cycle` (file order, wrapping) or `random` (uniform choices,
repeats allowed, with an instance-local seed for reproducible tests). The pause
is the minimum interval between attack starts, including attack time; an
unfinished sequence delays the next start. The first attack starts after that
interval. Selection and timers belong to each boss, so inactive rooms pause.

Attacks have unique nonempty names and nonempty ordered action lists using the
shared action library. `wait(seconds)` and `telegraph(seconds)` consume time;
instant actions run in order at a boundary, and unused time passes to the next
action. Boss action parameters (pixels, seconds, pixels/second) are:

| Action | Parameters and completion |
| --- | --- |
| `glide_to_player` | `speed`, `above_floor`: set a nonblocking glide to the captured player x and floor minus height. Height 0 preserves the current y. |
| `glide_to_floor` | `speed`: set a nonblocking glide to the captured x and floor minus half the boss height. |
| `damage_target` | `radius`, `damage`: immediately damage a player within the captured x radius, even if still gliding. |
| `summon` | `inset`: spawn two stationary patrollers this far from the arena's sides. |
| `spawn_rings` | `count`: place this many random arena rings immediately. |
| `explode_rings` | `radius`, `damage`: explode pending rings and damage a player inside any ring. |
| `jump_to` (alias of shared `jump_to_player`) | `dx`, `dy`, `speed`: glide to the captured player position plus offsets, clamped to the arena; complete on arrival. Use `dy: -200.0` for 200 pixels above the player. |
| `hover` | `seconds`: hold position for the duration. |
| `slam_down` | `speed`: descend to the floor; complete on landing. |
| `spawn_shockwave` | `radius`, `damage`: immediately damage a player within the horizontal radius of the boss. |
| `area_blast` | Shared `count`, `radius`, `fuse_time`, `damage`: create arena circles, wait for the fuse, then explode them. |
| `pose` | Shared `pose_name`, `blend_secs`: instantly hold a named pose on the boss's body (none returns to idle). The pose outlasts the attack while a glide it started is still moving and clears once the boss is idle and has arrived; a bodyless boss may only use `pose_name: None`. |

The ground-pound sequence (`jump_to` 200 above the player, `hover` 0.5 seconds,
`slam_down` at speed 100, `spawn_shockwave`) exists only in a test fixture.
Boss-only effects and nonblocking glides are rejected in enemy behaviors and
are not added to the enemy editor's action picker. The shared jump, hover, slam,
and area blast actions keep their existing enemy behavior and controls.
Existing enemy horizontal movement actions are rejected in
boss attacks. Loading rejects unknown/missing fields or action types, duplicate
boss/attack names, zero health, invalid size or placement, missing references,
negative/nonfinite values (signed finite jump offsets are allowed), zero boss
movement speeds, noninteger damage outside
0..65535, and ring counts outside 1..256. Errors identify the file, boss, attack,
action index, and invalid parameter. F5 validates bosses before applying a
reload; existing encounter progress remains intact. Room saves preserve boss
placements; this task adds no boss editor controls.

The playable arena uses `src/boss_special.rs`: a boss (health from its definition) cycles Slam,
Summon, and Rings roughly every three seconds. Move out of the red slam zone
and pending red rings; orange rings have already exploded. Summoned enemies
use normal enemy combat. Each melee swing deals one hit (10) of boss damage, and defeat
unlocks the exit and drops twenty collectible coins after a brief effect.
Inventory and inactive rooms pause the encounter. The game imports each enemy
and coin spawn once into the room's existing lists for combat and collection.

`Room::exits_locked()` derives its answer from the room's `boss_special`
(locked while it exists and is not defeated) instead of storing a second lock
flag, and `exit_at` enforces the lock for every exit. Boss health and defeat
persist through respawn and room travel, and inactive rooms and the inventory
pause freeze the encounter. The earlier fixed-attack `src/boss.rs` (an Ash
Warden with a hardcoded rectangle sweep) was never placed in a real room and
has been removed; `boss_special` is the only boss system.

## Mini-bosses

A mini-boss is a boss placed in a room that is not the run's final boss room. There is no separate kind:
it is the same `BossDefinition`, the same `boss_special` and the same HUD bar as the final boss. The
Cinder Hound (`assets/bosses/cinder_hound.ron`, 80 health, three telegraphed attacks) in the Cinder Den
(`assets/rooms/room_121.ron`, a Middle piece of weight 2 with one Charm slot) is the one that ships.

What exists:
- **A boss in a Middle piece.** A piece may hold a boss placement. The generator treats the piece like
  any other Middle piece, so the boss comes with it (`docs/pieces.md`).
- **Min tier.** A boss placement's `min_tier` (`docs/run-and-profile.md`) keeps it out of the room below
  that tier. `Layer::apply_room` (`src/game/tier_link.rs`) drops a boss whose `min_tier` is above the
  run's tier before the room is built, so a left-out boss locks nothing. A mini-boss ships at `min_tier`
  1 or more, so at tier 0 its room is a quiet arena with the reward free. `tests/shipped_content.rs`
  checks this for every piece that holds a boss and is not a Boss piece (structure only).
- **Exit locking.** `Room::exits_locked()` is true while the boss lives, so every exit and door of the
  room stays shut until it falls, and then opens. Defeating it fires `BossDefeated`, and
  `settle_combat` clears the run only when the room is the final boss room, so a mini-boss never ends
  the run, and the final boss still does after one has fallen. `src/game/mini_boss_tests.rs` plays this
  on fixtures.
- **Reward.** The piece's slot is an ordinary slot (a Charm slot in the Cinder Den). It sits where the
  player can reach it during the fight; defeating the boss is not needed to take it.

What does not exist:
- **A mini flag.** Nothing marks a boss as a mini-boss. It is a boss whose room is not the final one.
- **A tier curve.** `min_tier` is one step: out of play below it, in play at and above it. A mini-boss
  is not stronger at tier 3 than at tier 1 beyond the scaling every boss gets (`scale_health`).
- **The checker modelling the lock.** Check dungeon does not treat a live boss as locking its exits, so
  it neither flags a mini-boss room nor proves it can be left. The room's path scripts walk it with the
  boss out of play (tier 0), and the boss's own attacks are stepped on the real definition in
  `tests/shipped_content/pieces_cinder_den.rs`.
- **Its own HUD bar.** It uses the final boss's bar. The HUD cue names only Slam, Summon and Rings;
  the Cinder Hound's attacks show under their own names.

Authoring a mini-boss: build the piece as a Middle piece, place the boss, set its Min tier to 1 or more
in the Room tools panel, give the player a way to take the slot during the fight, and check the room at
tier 0 (no boss) and at the tier it appears (F4 tier, then Test room: it plays at the profile's tier).
