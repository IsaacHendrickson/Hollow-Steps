# Gates: marking what a crossing needs

A key blocks entry and the game enforces it (`docs/keys-and-locks.md`). An ability (Dash, Double
Jump, Wall Jump) is different: **the game never checks it.** A room's geometry needs it (a gap too wide to jump, a
ledge too high) and the author *marks* the crossing so the tools know. The mark is a claim that
nothing enforces: play never reads it. Only the dungeon checker (`src/dungeon_check.rs`) and the
room editor use it. The reach envelope (`src/reach.rs`) is how the editor helps the author size
the gap so the claim is likely true; the proof, a bot that tries the crossing, is a known limit.

## The model

A **gate** says: in this room, going from entrance X to exit Y needs these abilities.

```ron
gates: [
    (from: Spawn, exit: Edge(edge: Right, offset: 120.0), needs: [Dash]),
    (from: Arrival(room: Custom(2), exit: Edge(edge: Left, offset: 40.0)),
     exit: Door(x: 600.0, y: 300.0, width: 48.0, height: 72.0), needs: [Dash]),
],
```

The ability names in a file are `Dash`, `DoubleJump` and `WallJump`; the editor and the checker's
sentences call them "Dash", "Double Jump" and "Wall Jump". A gate that needs two is
`needs: [Dash, DoubleJump]`.

- **Directed.** Going from X to Y is its own fact. Y to X is free unless a gate says otherwise
  (falling into a pit needs nothing, climbing out may need Dash).
- **Absent means free.** A room with no gates behaves as before; `gates` is left out of the file
  when empty (`#[serde(default, skip_serializing_if = "Vec::is_empty")]`), so older room files load.
- **`needs` lists abilities and means all of them.** It is never empty (an empty list is the
  same as no gate) and holds each ability once; the editor keeps them in the order of
  `Ability::ALL`. The ability names come from `Ability::ALL`, so a new ability appears in the
  editor's checkboxes, the file and the checker by itself (the Double Jump did, with no change to
  any of them; only the reach preview has to be told what each ability is for).
- **An entrance** is the room's `Spawn`, or an `Arrival` of another room's exit that leads here,
  named by *where it comes from*: that room and that exit. Never by where it lands.
- **An exit** is identified by `(edge, offset)`, the way `OpenedExits` does, never by its place in
  the list (the editor reorders and deletes exits). A door has no edge or offset, so its
  rectangle tells it apart: `Door(x, y, width, height)`.

## What the two open questions are settled as

**An arrival point moves.** Nothing changes in the gate. An entrance is named by its source, so
moving the point where the player lands (`move_inbound_arrival`, or dragging it on the canvas)
cannot detach a gate. If the arrival moves to a place that no longer needs the ability, or needs more,
the author changes the gate; the editor does not guess.

**A gate names no entrance.** This happens when the other room's exit was moved, re-linked
elsewhere or deleted. The gate is *kept in the file*, because the author's work is not ours to
throw away while a link is being redone. It is reported, not enforced:

- the Room tools panel lists it as a problem, with a Remove button;
- Check dungeon reports it, naming the room (it applies to no entrance, so it changes no result);
- Save is not blocked.

Moving an exit **in the room it belongs to** re-keys that room's gates on it (they follow the exit),
and deleting the exit deletes its gates. The same edit made to an exit in room B leaves room A's
gates that come from it orphaned (a known limit; Link... again and tick the boxes).

## The abilities a gate can name

Each ability is granted by its own pickup (`Item::Dash`, `Item::DoubleJump`, `Item::WallJump`) and
the checker holds them separately: a Dash does not open a gate that needs the Double Jump, nor any
other way round. A
gate that needs two opens only when both lie before it, and the checker's sentence names only what
is missing ("needs Double Jump, which cannot be picked up before it"; when neither can be had,
"needs Dash and Double Jump, ..."). A trap names what the player holds there ("with Dash, no exit can
be taken").

What each is for decides what the reach preview checks (`docs/reach.md`): a Dash crosses a gap longer
than a jump; a Double Jump crosses a longer gap and reaches a higher ledge; a Wall Jump reaches a
higher ledge beside a wall. Pick the ability whose interval the crossing falls in.

**Wall Jump** (what it does and its numbers: `docs/reach.md`) is built as an ability: its pickup, the
gate checkbox, the checker and the generator. A generated run places it only when a piece's gate asks
for it, and no shipped piece does yet. The envelope covers a ledge beside a wall (a jump and one
kick, 287 px at the shipped tuning) and the widest shaft (262 px). It does not cover that one wall
alone can be climbed to any height, or that a kick may get past a gate marked for another ability
(a ledge gate marked Double Jump beside a wall, say). Mark and test such a crossing with that in
mind.

## Validation

A room with gates is valid when: every `needs` is non-empty with no repeated ability, every `exit`
names an exit the room has, and no two gates have the same `from` and `exit`. An unknown ability
is a parse error naming the room file. Whether an entrance exists is not validation (it depends
on other rooms); see above.

## Where it lives

- `src/gates.rs`: the types, the `RoomLayout` and `RoomDraft` methods, validation, re-keying.
- `src/gates/session.rs`: the entrances of the room being edited, orphans, setting a gate.
- `src/editor_panel/gate_panel.rs`: "Reaching this exit" and the orphan list.

## What the sweep covers (a gate at maximum buffs)

A gate mark is a claim. A piece's script proves it at base stats with one hand-made path, but move
speed charms and upgrades lengthen every jump. `tests/support/path/sweep.rs` plays a *family* of
scripts instead of one, so a gate can be checked with every move speed buff at its maximum
(`reach::buffed_player`: the same layering `src/reach.rs` uses for its no-ability scenario).
`check_gate_holds_at_max_buffs(room, arrival, target, lack, buffed)` (`path/gate.rs`) answers one of
three things:

- **held**: with everything held at base stats (`PlayerConfig::default()`) the family finds a way,
  and with no ability at `buffed` (maximum buffs) it finds none;
- **not covered**: the family finds no way even with everything held, so it is too narrow for this
  crossing and says nothing about the gate. Reported, never a failure;
- **not held**: with no ability at maximum buffs a script gets there. The result names the script,
  how it crosses (a plain jump, a dash, an air jump) and the longest jump the sweep managed, to
  set beside `Reach::of(buffed)`.

The family, for each heading (right and left): run `a` ticks, press jump and hold it `h` ticks, keep
running to the script's time limit (the room's width at that move speed plus 240 ticks). `a` is 0 to
the longest run the room allows from the arrival (until the body leaves the ground, plus the coyote
window, or stands still), in steps of 1. `h` is 1 to the full jump hold (the ticks a standing jump
still rises: 82 at the shipped numbers), in steps of 2. With Dash held, the variant that dashes `d`
ticks after the jump; with Double Jump held, the variant that presses jump again `d` ticks after the
first (held the full hold). `d` is 0 to 40 or to the full jump hold when that is longer, in steps of
2: the best second key comes near the top of the jump, which a dash 40 ticks in does not reach.

At most 30,000 scripts per call (`MAX_SCRIPTS`). A larger family is *widened*: the steps of `a`, `h`
and `d` are all multiplied by one number (`Sweep::widen`, 1 when the family is whole), never cut
short. The jump-only family is played whole in a room of the shipped size; the family with both
abilities is not. A replay stops when its answer is settled (target reached, hazard touched, the
body standing still after its last key). An exit target counts at the first touch, an area when the
body stands in it at any tick.

`tests/shipped_content/gates_at_max_buffs.rs` runs the check on every gate the shipped pieces mark, at
the buffs built from the shipped charms and upgrades, and fails when one is *not held*; *not covered*
gates are printed (`cargo test gates_at_max_buffs -- --nocapture`), with a control sweep that holds
everything at maximum buffs to show the family can solve the crossing at that speed.

What it does not cover: a family is evidence, not proof (another input might cross); the full
input-searching bot is still a later task. **It has no wall-kick script**: none turns round off a
wall, so a crossing that needs a chain of kicks comes out *not covered*. One jump, one second key: a second hop, a pogo, a climb out
of a pit and a route through another room are not tried, nor enemies, projectiles, switches or
walls that break. Only maximum move speed is tried, because no other buff changes a jump. The sweep
without `lack` holds no ability at all, since the claim is about the jump with no ability
(`docs/reach.md`); a gate that *another* ability crosses is a different claim, and the intervals
overlap (at the shipped numbers the Double Jump reaches as far as the Dash).

## Known limits

- Nothing proves a marked crossing: no bot yet. Use Test room, with and without the ability. The sweep
  above is evidence at maximum buffs, not proof.
- A gate names abilities, not lengths: nothing compares the crossing to the reach numbers. The reach
  preview shows them beside the room, and Check dungeon trusts the marks.
- A crossing that needs two abilities used together (a dash after an air jump) is a gate that names
  both, but no reach number covers the pair.
- A gate covers a whole entrance to an exit; regions inside a room are not modelled (a pit is
  its own small room for now).
- Exits of another room that move or are deleted orphan the gates that come from them.
- A generated loop (`docs/dungeon-gen.md`) never joins a room whose piece has a gate, and never links
  the two sides of a gated crossing, so no loop is a way round a gate.
