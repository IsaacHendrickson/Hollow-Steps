# Dungeon pieces

A **piece** is a room that is marked as something a generator may build a dungeon from, with
**pickup slots**: spots where the generator may put a key, an ability or a charm. This slice is the data, the
editor and the checks. Nothing builds a dungeon from pieces yet and nothing in play reads the mark
or the slots, so a room that is a piece plays exactly as it did.

## What a piece is

Two optional fields of a room file (`RoomLayout::piece` and `slots`, `src/piece.rs`). Both are left out
of the file when empty, so every older room loads unchanged and a room that is not a piece
saves as it always did.

```ron
piece: Some((role: Middle, weight: 3)),
slots: [
    (position: (420.0, 440.0), kind: Key),
    (position: (500.0, 440.0), kind: Any),
],
```

- **Role.** `Start` (where a run begins), `Middle` (anywhere between), `Boss` (the last room).
- **Weight**, 1 to 10, default 1: how likely a generator is to pick this piece. Stored and
  validated here; nothing reads it yet.
- **Pickup slot.** A point (the center an item's center would have) and a kind: `Key`, `Ability`,
  `Any` (a key or an ability, never a charm) or `Charm` (a charm, drawn with a C). A room holds at
  most 8.

A mark and slots are checked with the room (`RoomLayout::check_piece`, run by every validation):
the weight is 1 to 10; at most 8 slots; every slot is a finite point inside the room, outside every
solid (the check an item gets); no two slots overlap (closer than an item's size on both axes).
Each failure is a named error that says which slot. A room that is not a piece keeps its slots and
they are checked the same.

The mirror (`docs/variety.md`) keeps the mark and flips the slots with the room.

## In the editor

Room tools has a **Dungeon piece** section.

- **This room is a piece** box, then **Role** and **Weight**. One undo step each (a dragged
  weight is one step).
- **Add pickup slot** puts an `Any` slot on the floor beside the spawn. Drag it like a hazard; the
  selected slot's panel has a **Kind** dropdown; Delete (or Delete selected) removes it. A slot is a
  dashed teal ring the size of an item, with K, A, ? or C in it.
- Unmarking a room keeps its slots; they do nothing until it is marked again.
- **Test room** plays the room without any slot: a slot is never a pickup.
- The unsaved-changes guard asks about a changed mark or slot like any other change.

## The pool rules

**Check dungeon** (the Room tools button, and `tests/shipped_content.rs`) ends with
`piece::pool_check(rooms, config)` (`src/piece/check.rs`). The pool is every room that carries a
mark; with none, nothing is reported and every other result stands. Otherwise (full text in
`docs/dungeon-check.md`):

1. At least one Start piece and one Boss piece.
2. Every piece has at least one exit.
3. No piece has a locked exit or a Key item: keys come from the generator through slots, so a
   key in a piece is a key the generator did not place. The problem says so and names the room.
4. A piece whose id is `start_room` or `final_boss_room` in `run.ron` has the matching role.
5. Every gate in a piece that names an arrival can be carried to another neighbour (below).
6. A piece with a gate that needs an ability has another piece with an Ability or Any slot, so
   the ability can be found somewhere.

A piece is walked like any room when the player can reach it. It is only never reported as "can never
be reached", because a pool piece belongs to the generator's pool, not the fixed dungeon.

## Marking a Dash crossing so it can travel

A gate (`docs/gates.md`) says that getting from one **entrance** to one **exit** needs an ability. An
entrance is the room's spawn, or the arrival of some other room's exit that leads here: *coming in from
room N through its exit E*. That names a neighbour, and a piece will have other neighbours once a
generator joins it elsewhere. A gate can still follow it if the piece has exactly one exit into room N:
that exit is the **port**, and a neighbour joined at the port is joined where the gate says.

To mark a Dash crossing in a piece:

1. Select the exit the crossing leads to. Under **Reaching this exit**, find the row of the
   entrance the player crosses from and tick **Needs Dash** (or **Needs Double Jump**).
2. A crossing from the room's own spawn is the piece's own: it always travels (nothing to do).
3. A crossing from an arrival needs the piece to have **exactly one exit into that room**. Link each
   port to its own room: two exits into the same room are two ports, and the gate cannot say which
   (rule 5 reports it, "has 2 exits into ..."); no exit into it at all means the gate names an
   arrival the piece cannot have.
4. Put an Ability or Any slot in some other piece (rule 6). A piece that needs a Dash is
   only fair when a Dash can lie somewhere else in the pool.

The rule checks that a gate *can* be carried. Carrying it to the neighbour a generator picks is the
generator's work, and a later task.

## A manual check

1. Mark two rooms as pieces, one Start and one Boss, and add two slots to one of them (a Key and
   an Ability slot).
2. Save, then press F5 (reload): the marks, roles, weights and slots are the same.
3. Check dungeon: the pool is a Start and a Boss piece with no problem about roles. Mark a third
   room Middle and place a Key item in it: Check dungeon reports it, names the room and says keys come
   from slots.
4. Select a piece, delete its exit (or use a room with none): Check dungeon reports the piece
   with no exit.
5. Unmark one room: its slots are still there (select one) and no longer count in the check.
6. Press Test room on a room with slots: no slot shows as a pickup.

## The shipped pool

`assets/rooms/room_101.ron` to `room_108.ron` are a starter pool, enough for the generator to run
(`rooms.min` is 6, so a Start, a Boss and at least four Middle pieces are the least that works). They
sit beside the fixed dungeon (`First`, `Second`, `Boss`), which they do not change: a fixed run never
reaches them, and Check dungeon does not report them as unreachable. Each is an ordinary room, so it
can be edited, renamed or deleted in the editor like any other. Their numbers start at 101 on purpose:
the editor gives a new room the lowest free number, so rooms you make by hand fill 1, 2, 3 and never
meet these. They are placeholders: platforms, shards and one enemy each, no hazards, no gates and no
authored locks or keys.

| Room | Piece | Weight | Ports | Slots |
| --- | --- | --- | --- | --- |
| `room_101` Gatehouse | Start | 1 | Right | none |
| `room_102` Stepping Stones | Middle | 3 | Left, Right | Charm |
| `room_103` Long Hall | Middle | 3 | Left, Right | none |
| `room_104` Two Ways Up | Middle | 2 | Left, Right, Right (upper) | none |
| `room_105` Cavern Split | Middle | 2 | Left, Right, Left (upper) | none |
| `room_106` Shard Cache | Middle | 2 | Left | Key, Any, Charm |
| `room_107` Watch Ledge | Middle | 2 | Left | Key, Charm |
| `room_108` Warden's Hall | Boss | 1 | Left | none (Ash Warden) |

The exits of these rooms are linked among themselves only so the authored world loads; the
generator rewires them. To play them, set `generator.enabled: true` in `assets/variety.ron` or choose
**Generate next run: Always** in F4 (`docs/dungeon-gen.md`). With eight pieces a run has 6 to 8 rooms,
and the dead ends (`room_106`, `room_107`, the only Key slots) decide whether a lock can be placed. Add
more Middle pieces to widen the variety (`docs/variety.md`).

## The designed pieces

Pieces built to the standard of `docs/room-design.md` (a plan, the preview, path scripts in
`tests/shipped_content/pieces_start_pool.rs`, `pieces_charm_slots.rs`, `pieces_corridors.rs`, `pieces_watched_ledge.rs`, `pieces_low_roof.rs`, `pieces_side_rooms.rs`, `pieces_gates.rs`, `pieces_barrier_yard.rs`, `pieces_swoop_gallery.rs`, `pieces_brute_hall.rs` and `pieces_spitter_run.rs`, a score). They follow the starter pool's numbers and
join the same pool; their exits point at the fixed rooms only so the authored world loads.

| Room | Piece | Weight | Ports | Slots | Idea |
| --- | --- | --- | --- | --- | --- |
| `room_109` First Steps | Start | 1 | Right | none | jump a pit that has a floor: a miss costs a climb |
| `room_110` First Spikes | Middle | 3 | Left, Right | none | the first spikes, seen from a safe ledge, a mirror image from both ports |
| `room_111` Ash Court | Boss | 1 | Left | none (Ash Warden) | a boss arena with a floor and two shelves to choose between |
| `room_112` Long Drop | Middle | 3 | Left (high), Right (low) | Any | a zigzag stack of ledges, walked down or climbed, with a risky side ledge that holds the slot |
| `room_113` The Watched Ledge | Middle | 3 | Left, Right | none (one `patrol` enemy) | a gatehouse lane under two low piers: the patrol is passed by waiting for the skylight bay and jumping there |
| `room_114` Low Roof | Middle | 2 | Left, Right | none | a small calm room: two low roofs, a skylight and a lit altar to hop, with a coin trail that climbs to it from both ports |
| `room_115` Hatch Hall | Middle | 2 | Left, Right, Door | none | a tall hall with a door on a high ledge, found by looking up: five ledges of 112 px climb to it, with a shard trail |
| `room_116` Spike Cellar | Middle | 3 | Door | Key | a hazard run: three spike strips (112, 160, 192 px) between stones, a lit plinth at the end holds the Key slot |
| `room_117` Quiet Alcove | Middle | 2 | Door | Ability | a half-view shrine: a two-tier altar under an open shaft of light, the slot on top, shards up one side and down the other |
| `room_118` Wide Gap | Middle | 2 | Left, Right | none | a 448 px pit only a Dash crosses (marked both ways, a coin lip each side); a miss lands on a climbable floor, so the gate is a claim, not a wall |
| `room_119` High Ledge | Middle | 2 | Left (low), Right (high) | none | a tall room with a 216 px ledge only a Double Jump reaches; the high port is on top, the way back is a drop |
| `room_120` Barrier Yard | Middle | 2 | Left, Right | none | a full-height barrier column with its switch set into it; a shelf at each port lets the nail strike it through the column, and coins lie behind it |
| `room_121` Cinder Den | Middle | 2 | Left, Right | Charm | a boss arena: the Cinder Hound (from tier 1) holds both exits shut until it falls; the slot is on the central dais |
| `room_122` Swoop Gallery | Middle | 2 | Left, Right | none | the Swooper over a sunken court: step aside from where it saw you, strike it where it lands |
| `room_123` Brute Hall | Middle | 2 | Left, Right | none | the Brute (from tier 1) between two plinths: hit and step back, or jump past it; an empty hall at tier 0 |
| `room_124` Spitter Run | Middle | 3 | Left, Right | none | two Spitters at two heights and rhythms: tap over the low shot, time the climb through the high one |

## Charm slots

A `Charm` slot is where the generator may lay a charm (`generate_with_charms`, `docs/dungeon-gen.md`).
It holds neither a key nor an ability, so the pool rules and the checker never count it: no rule needs a
charm, and a piece with only Charm slots has no slot for a lock's key. It follows every slot rule (finite,
inside, off solids, apart, at most 8) and the mirror. In the editor: Add pickup slot, then Kind: Charm;
the canvas ring shows a C.

Three starter pieces carry one, each added with the editor's own Add pickup slot (never by hand in the
file) and dragged to its place; nothing else in those rooms changed:

| Room | The slot | Why there |
| --- | --- | --- |
| `room_102` Stepping Stones | on the last stone, by the Right port | a hop-by-hop climb of 70 px from the Left port, one hop from the third stone from the Right |
| `room_106` Shard Cache | far end of the floor, past the Key slot | a dead end behind a patrol; a walk reaches it |
| `room_107` Watch Ledge | far end of the long ledge, beyond the Key slot | a dead end at the top of three hops of 70 px |

`tests/shipped_content/pieces_charm_slots.rs` proves each slot rests on a solid, is reached from every
port (a script played on the real `Player`, with roomy take-off windows) and that the way back leads out
through a port. The replay does not play enemies, so the patrol and the chaser of these rooms are not in
those proofs. A piece's own tests that name its slots (`slots.is_empty()`, an exact list) are why the
designed pieces `room_112` to `room_120` were left alone.

## Top and Bottom ports

A vertical link is two-way: a Top port pairs with a Bottom port. What each does for the player:

- **Top exit.** Triggers when the player's head reaches the room's top edge, so a jump from a ledge under it
  goes through (no-ability jump height, `docs/reach.md`). Arriving at a Top port, the player hangs just under
  the exit and falls into the room.
- **Bottom exit.** Triggers in the bottom 32 px of the room, and the player never goes below `floor_y`, so
  `floor_y` must be within 32 px of the room's bottom edge (shipped rooms use the edge itself). The way in is a
  drop onto the exit. Arriving at a Bottom port, the player rests on the floor or a solid beside the exit
  (one step clear, on the side toward the middle of the room; a centered exit takes the left) or on a ledge over
  it, never hanging above it, which fell back through the exit at once. So a piece with a Bottom port needs a
  floor or a solid at least 32 px wide within about 32 px of the end of its span, or a ledge over it up to 128 px
  above; linking says "no free spot" otherwise.

## Known limits

- Slots hold keys, abilities and charms only. No coins.
- A piece cannot hold a lock (rule 3): the generator places keys and decides what they open.
- One-way links are not pieces' business yet: a piece's exits are counted as plain exits.
- The pool rules only say a pool is fit to be built from; they do not prove a dungeon can be assembled
  from it, or that it can be won. `generate` (`docs/dungeon-gen.md`) builds from the pool by weight,
  places items in slots and carries gates, and says in a `GenError` when it cannot. Nothing in the
  game calls it yet.
- A piece in a fixed dungeon is checked like any room, and the pool rules apply to it as well.
- A vertical link is two-way: there are no one-way drops yet.
