# Art direction: dark silhouettes, glowing accents

The owner picked this look on 2026-12-17. All art is original: do not copy Hollow Knight or any
other game.

Approved references, in `docs/art/`:

- `look-a.png`: the look in room_102 (`cave`); `look-a-sprites.png`: its sprites enlarged.
- `look-a-player-idle.png`, `-player-run.png`, `-enemy.png` (the `chase` enemy), `-coin.png`: the
  frames at 1 pixel per art pixel, side by side (player 24x30 each, enemy 24x21, coin 10x10).
  Start the real sprites from these, padded to the canvas sizes below.
- `look-a-palettes.png`: the four terrain palettes below in the same room.

## Pixel grid

- One art pixel is 2x2 pixels of the 960x540 view, so the art canvas is 480x270. **Art size =
  world size / 2.**
- Sprites sit on whole art pixels, use nearest filtering and flip by facing. No rotation.
- Scale a sprite by whole numbers only. (The 1.1 scale in today's body templates does not carry
  over.)
- Partial transparency only for glow, light, fog and particles.

## Light and outline

- **No outlines.** Characters are near-black shapes in front of a lighter background.
- **Light comes from above** (never from a side, because sprites flip): a 1 px rim `#1d2140` on the
  top edges of characters, and a lit line along the top of walkable ground.
- **Glow** is a baked halo of 1 or 2 px around accents (outer ring faint), plus the existing glow
  pass (`data/postfx.ron`). Only accents, pickups and the ground's lit line glow.

## Colors with a meaning

| Meaning | Color | Used on |
|---|---|---|
| body | `#07060f` | every character and hazard shape |
| player | `#45e0d8`, shade `#1f8f9a`, eyes `#aefcff` | scarf, eyes, slash, health |
| danger | `#ff4f6d`, eye core `#fff0c0` | enemy eyes and spikes, projectiles, hazard tips, boss bar |
| warning flash | `#ffd6de` | accents of an enemy that is about to attack |
| reward | `#ffd45c`, core `#fff6cf` | coins, shards |
| magic | `#b48cff` | charms, mana |
| usable | `#ffe9b0` | switches, shop lantern: a slow pulse |
| breakable | `#c9c6d9` | cracks and chipped edges |

Danger pink-red is on everything that hurts and on nothing else. Keep player cyan and reward gold
off scenery. Exits are a soft glow in the preset's lit-line color; a locked exit has black bars.

## Terrain palettes

| | cave | stone | mossy | ruins |
|---|---|---|---|---|
| background top | `#262a58` | `#252a33` | `#162e27` | `#2e2530` |
| background middle | `#4a5a92` | `#5d6878` | `#3f6b55` | `#7a6470` |
| background bottom | `#32406e` | `#3b4452` | `#27483b` | `#51414d` |
| far layer | `#39457a` | `#495363` | `#315643` | `#64505d` |
| near layer | `#272f5c` | `#2c333f` | `#1c3a2e` | `#392d38` |
| ground fill | `#090814` | `#0a0b0f` | `#07100c` | `#100b0f` |
| ground speckle | `#12112a` | `#151821` | `#0f1f17` | `#1d151b` |
| lit line, row 1 | `#3fbfc0` | `#b9cbe0` | `#9fdc6a` | `#e6cfa8` |
| row 2 | `#1b4a62` | `#46566c` | `#3d6b3a` | `#7d6652` |
| row 3 | `#101d38` | `#1a2230` | `#12261b` | `#2a2026` |
| plant stem / tip | `#1f7f86` / `#9ff6ee` | `#5d7590` / `#dbeaff` | `#4c8a46` / `#d4ff9e` | no plants |
| motes | `#8ff0e6` | `#dbeaff` | `#d4ff9e` | `#f0dcc0` |

`cave` is the approved sample exactly. For any new color keep this brightness order (luma =
0.299 R + 0.587 G + 0.114 B, 0 to 255): ground fill at most 15, background 35 to 110 (near layer at
least 45), lit line at least 150.

## Sizes

Characters anchor at the bottom center of the canvas, on the bottom center of the hitbox. The solid
body fills the hitbox to within 2 art px; only soft parts (scarf, wings, horns, tail) reach further.

| Character | Hitbox (view px) | Hitbox (art) | Canvas (art) |
|---|---|---|---|
| player | 32x48 | 16x24 | 32x32 |
| `chase`, `patrol` | 36x36 | 18x18 | 24x24 |
| `scout` | 30x40 | 15x20 | 24x28 |
| `scittish` | 32x40 | 16x20 | 32x28 |
| `swooper` | 34x30 | 17x15 | 32x24 |
| `brute` | 56x72 | 28x36 | 40x44 |
| `spitter`, `spitter_perched` (one sheet) | 36x32 | 18x16 | 24x24 |
| Ash Warden | 48x48 | 24x24 | 48x40 |
| Cinder Hound (drawn 56x40) | 40x32 | 20x16 | 48x32 |

A new enemy: canvas = art hitbox plus about 6 to 16 px, rounded up to a multiple of 4.

**Tiles** are 16x16 per preset: top, two top corners, sides, underside, two bottom corners and at
least 3 fills, chosen the same way every time a room loads and clipped to the solid. A thin platform
is 20 view px, so the top 10 rows of a tile must read on their own. Room boundaries are 20 to 32 art
px thick. Plants (32x8 strips) and hanging rock stand at most 6 px off a surface, are thin, and never
look solid or sharp.

**Backgrounds** are layers that tile sideways, 480x270: the gradient, a far layer, a near layer and
drifting motes, with more movement the nearer the layer.

**Props** anchor at their center.

| Prop | World size (view px) | Canvas (art) |
|---|---|---|
| coin | 16x16 circle | 10x10 |
| item, shard | 16x20 | 12x12 |
| charm | 16x16 | 12x12 (menu icon 16x16) |
| projectile | 12x12, 14x14 | 12x12 with halo |
| shop (stall and keeper) | 40x48 | 32x32 |
| door | 48x72 | 24x36 |
| hazards, switches, barriers, breakable walls, crumbling and moving platforms | from room data | 16x16 pieces, clipped to the rectangle, never stretched |

**Effects**: the slash matches the real hit area (forward 19x16, up and down 20x19 art px); the boss
slam has a 28 px radius and its rings 24 px.

**HUD**, on the same grid: health bar 140x9, mana bar 140x6, boss bar 180x6, coin icon 10x10, pixel
font at least 5x7. Panels are near-black with a 1 px lit edge; the selection is player cyan.

## Animation

A loop lists its time per frame. An action with a gameplay timer spreads its frames over that timer,
which is read from data and never copied into the sprite (current values in brackets).

| Player | Frames | Time |
|---|---|---|
| idle | 4 (breath, blink) | 200 ms, blink 120 ms |
| run | 6 | 80 ms |
| jump, fall | 2 each | 100 ms; hold the last (jump), loop (fall) |
| wall slide | 2 | 100 ms |
| dash | 2 | dash (0.2 s) |
| heal | 4 | 150 ms |
| attack forward, up, down | 3 each | swing (0.12 s) |
| hurt | 2, plus a white flash | 150 ms |
| slash effect | 3 | swing (0.12 s) |

| Enemies and bosses | Frames (boss) | Time |
|---|---|---|
| idle | 4 (6) | 200 ms |
| move | 4 | 100 ms |
| `fly_up`, `fly_down` | 2 each | the flap rate drives the swap |
| warning | 2 (3) | 80 ms loop for the whole warning (0.2 to 1.1 s) |
| `strike`, `leap`, `stomp`, `recoil`, `ash_warden_slam`, `ash_warden_dash` | 2 | 60 ms, then hold |
| recovery | 2 | 200 ms |
| hurt | 1, plus a white flash | hurt time (0.15 s) |
| death | 4 (8) | death time (0.4 s) |

Coins spin in 4 frames of 120 ms. Dust has 3 frames and death bursts 5, at 80 ms.

## Warnings

Animations are named after the pose names behaviors already use, so what warns today is:

| Animation on screen during the warning | Used by |
|---|---|
| `windup` | `chase`, `scittish`, `spitter`, `swooper`, `brute`, the `scout` stomp, Cinder Hound Lunge |
| `crouch` | the `scout` hop |
| `crouch`, then `leap` | Cinder Hound Pounce (`leap` is held while it hangs overhead) |
| `flare` | Cinder Hound Quake |
| `ash_warden_windup` | Ash Warden Slam and Dash |

For `brute` and `swooper`, `crouch` is the recovery after an attack: draw it spent, not coiled.

## Checklist for a visual change

- [ ] Before and after shots (`tools/shots.sh`), looked at.
- [ ] In greyscale, the player, every enemy and every hazard are found at a glance at 100% size, and
      the player is told from enemies by shape alone.
- [ ] Every character is recognizable filled solid black.
- [ ] Each warning frame differs from every idle frame in **outline**, not only color, and its first
      frame already shows the full pose.
- [ ] Nothing alive is perfectly still: it loops at least two frames that differ.
- [ ] What hurts, what breaks and what can be used differ in shape and color.
- [ ] No background element looks like a platform (no lit line) or a hazard (no pink-red).
- [ ] With F3, the solid body covers the hitbox.
