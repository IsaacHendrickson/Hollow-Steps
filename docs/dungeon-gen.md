# Dungeon generator

`generate` (`src/dungeon_gen.rs` and `src/dungeon_gen/`) builds a dungeon from a pool of pieces
(`docs/pieces.md`) and a seed, and proves it with the dungeon checker (`docs/dungeon-check.md`).
It is pure: no files, no window, no clock. The game calls it when a run starts (see "A generated
run" below), and `generate` itself does not look at the `enabled` switch of the `generator`
section in `variety.ron` (`docs/variety.md`): the game's own decision does (`decide_generation`).
The shipped `assets/variety.ron` has `enabled: true`, so a run in the shipped game is generated.

```rust
generate(pieces, hub, config, rules, seed) -> Result<DungeonPlan, GenError>
generate_with_charms(pieces, hub, config, rules, charm_ids, seed) -> Result<DungeonPlan, GenError>
```

`generate` is `generate_with_charms` with no charm ids. Both are described together below.

- `pieces`: every room that has a piece mark, as `(RoomId, RoomLayout)`, in any order.
- `hub`: the hub room, `(config.hub_room, layout)`, with an exit to `config.start_room`.
- `rules`: the `generator` section (`GeneratorRules`): `rooms`, `spine`, `keys`, `charms`, `loops`
  (each `(min: .., max: ..)`), `mirror_percent`, `side_lock_percent`, `attempts`. Every number is
  validated first and a bad one is refused naming the field (`generator.rooms.min must be ...`).
  `charms` is 0 to 8 and left out of a file it is 0 to 0; `loops` is 0 to 4 and left out it is 0 to 0;
  `side_lock_percent` is 0 to 100 and left out it is 0.
- `charm_ids` (`generate_with_charms` only): the ids of the charms a run can find. Order and repeats do
  not matter (they are sorted, each once). An empty list means `charms` counts as 0 to 0.
- `DungeonPlan`: `seed`, `rooms` (`PlannedRoom { instance, piece, mirrored, layout }`, the start room
  first, then the spine up to the boss room, then the side branches), `loops` (each extra link as
  the ids of its two rooms), the rewired `hub` layout and `attempts` (the attempt that worked, from 1). `plan.catalog()` is every room as the checker takes
  it, the hub first.

The same inputs always give the same plan, whatever order `pieces` comes in: the pool is sorted by
room id first, and every random choice comes from `stream(seed, "dungeon-gen", key)` with the
attempt number mixed into the key, so attempt 2 is a fresh draw (`docs/variety.md`, streams).

## How an attempt goes

1. Each piece is mirrored (`mirror_layout`) with `mirror_percent`, drawn per piece.
2. A tree grows: a **spine** from a Start piece to a Boss piece (length within `spine`), the links on
   it that get a lock, rooms that make room for each key and ability, then side branches of one
   to three rooms until the count is within `rooms`. Pieces are picked by weight; a piece is used at
   most once.
3. With `side_lock_percent`, some locks may move off the spine into side branches (below). The keys
   and abilities that are needed are matched to slots (a bipartite matching, so one slot never serves
   two items).
4. With `loops`, extra links are added between rooms already there (below).
5. The rooms are built (rules below) and `dungeon_check::check(&plan.catalog(), config)` judges the
   result. Empty means done; anything else starts the next attempt, up to `attempts`.

## The rules a plan follows

1. **Ids.** The Start piece becomes `config.start_room`, the Boss piece `config.final_boss_room`, every
   other piece keeps its id. A piece is used at most once.
2. **Mirroring.** Each piece is mirrored with `mirror_percent` (0 never, 100 always); a mirrored piece
   is `mirror_layout` of the authored room.
3. **Ports.** An exit is a port. Two ports pair when their edges are opposite (Left with Right, Top
   with Bottom) or both are doors. Joined exits are two-way: each has `target_room` set to the other
   room, `spawn = arrival_next_to(...)` of the exit it meets, and `arrival_error` of that spawn is
   `None`.
4. **Unpaired exits** are removed, and so are the gates that name them (as the exit or as the exit
   they arrive from).
5. **Arrival gates** are carried to the new neighbour at the same port (a gate that names an arrival
   keeps its exit and needs, and now arrives from the neighbour's exit that leads here).
6. **The hub's** exits to the start room keep their target and get the start room's spawn.
7. **The plan is a tree, plus loops.** Without its loops the plan is a tree: the spine (the way
   on it from start to boss) is within `spine`, the room count within `rooms`. Up to `loops` more
   two-way links then join rooms of that tree (see "Loops and one-way drops"), so with loops a
   player may have a shorter way to the boss room's door than the spine.
8. **Locks.** `k` links, with `k` within `keys`, are locked on the exit that leads away from the
   start. They are on the spine unless `side_lock_percent` moves some to side links, and are numbered
   1 to `k` in the order met walking out: spine order, a spine room's side locks before the link
   onward. Each side lock guards a filled slot (see "Locks on side branches").
9. **Keys.** Key `i` lies in a Key or Any slot of a room the player reaches without crossing lock
   `i` or any later one.
10. **Abilities.** Each ability a gate needs is placed once, in an Ability or Any slot reachable before
    the first gate that needs it. An ability item a piece already holds counts as placed.
11. **Slots.** A filled slot becomes an item at the slot's position; an empty slot is dropped. A
    planned room carries no piece mark, no slots and no map cell.
12. **Charms.** With charm ids, a count `n` is drawn within `charms`, no more than the Charm slots of
    the rooms joined and no more than the charms to give. `n` different charms lie in `n` different
    Charm slots of any room but the hub (the start and boss rooms count), each a `CharmPlacement` at the
    slot's position in that room's layout (`RoomLayout::charms`). A charm a piece already holds is not
    given again; a Charm slot left empty is dropped like any empty slot. A charm gates nothing, so the
    checker is not asked about it. One stream (`charms`) per attempt draws the count, then the charms,
    then the slots, so nothing else about a plan changes when charms are asked for.

A plan is valid when the checker finds nothing. `tests/support/plan_rules.rs` checks rules 1 to
11 and the loop rules on every plan from the plan and the pool alone, in
`tests/dungeon_generator.rs`, `tests/dungeon_side_locks.rs` and `tests/dungeon_loops.rs`; rule 12 is checked on the fixture pool with Charm slots in
`tests/dungeon_charms.rs`.

**`charms.min` is kept.** When the rooms an attempt joins hold fewer Charm slots than `charms.min` (cut
down to the charms there are), the attempt stops at `charms.min is N but the rooms joined hold only M
Charm slots` and the next one draws other rooms. A pool where Charm slots are rare therefore needs more
attempts; the pool check below refuses a pool that cannot hold the minimum at all.

## Locks on side branches

`generator.side_lock_percent` moves some of the drawn locks off the spine, so a branch can be
shut behind a key. It never adds a lock: `keys` still says how many there are.

- **Side link and branch.** A side link is any link that is not on the spine. Its branch is every
  room behind it, seen from the start. The lock is on the exit that leads into the branch, so the
  way back is open.
- **Numbering.** One sequence, 1 to `k`, in the order a player walking out from the start meets
  the doors: by the spine room they hang from; at one spine room its side-branch locks first (a
  room nearer the spine before one behind it), then the spine link onward. A lock behind another
  always has the higher number. With no side lock this is the old spine order.
- **Where key `i` lies.** A Key or Any slot of a room reached without crossing lock `i` or any
  later one, side locks included. So a side door's key is never past the next spine door. A spine
  key may lie behind a side door that comes before its own door: that side door then has to be
  opened.
- **Which branches may be locked.** Only one that holds something of its own: a slot that is
  filled (a key or a charm) behind the lock and not behind a deeper locked door. Abilities never
  lie behind a lock, and items a piece's author placed do not count.
- **How a lock gets there.** The dungeon is first built as before, every lock on the spine. Then
  each lock, in spine order, is with `side_lock_percent` chance moved: the side links are tried in
  a shuffled order (stream `side-lock`), and the first that leaves every key and ability a slot
  and every side lock something to guard is taken. With none, the lock stays on the spine. So the
  percentage changes only where locks and keys are: the rooms, their order, their mirroring and
  the charms are the same, and a seed needs no more attempts for it. (The checker still judges the
  result; if it refused a moved lock the next attempt would draw again, which no tested seed does.)
- **Rule 8** becomes: `k` locks, `k` within `keys`, on spine or side links, each on the exit
  leading away from the start, numbered as above. **Rule 9** keeps its wording; "later" now counts
  side locks.
- **The checker does not change.** It walks `(room, entrance)` pairs holding a set of key numbers,
  and a lock is a property of an exit wherever that exit is. Each number still has one lock and one
  key, so no door can use up another's, and the way back out of a branch is never locked.

On the test pools, seeds 0 to 1999 at 100 put a side lock in 477 plans without charms and 660 with
one or two, and at 40 in 334 with charms; mean attempts stay 2.5 and 3.9, the same as at 0. The
shipped pool is poorer in slots: of seeds 0 to 999, 63 get a side lock at 40 and 165 at 100. More
Charm slots in dead ends raise that.

## Loops and one-way drops

A tree has no shortcut and no second way home. Three kinds of extra link were compared. All three
keep the tree and add to it, so nothing that could be reached stops being reachable.

| | (a) Loop | (b) Drop | (c) Locked shortcut |
| --- | --- | --- | --- |
| What it is | a two-way link between two rooms at least three tree links apart | a Bottom exit into a room nearer the start, which keeps no exit back | a loop locked at its near end, open from the far end |
| Rule 3 (ports) | unchanged: the two free exits must pair | the lower room's **Top exit** is removed once the arrival beside it is placed | unchanged |
| Rule 4 (unpaired) | unchanged | also removes that Top exit and the gates naming it | unchanged |
| Rule 7 (shape) | "a tree, plus up to `loops` links" | "a tree, plus up to `drops` one-way links" | as (a) |
| Checker | handles it as it is | handles one-way exits; **misses** a key stranded above a drop | handles the lock; no "opens from behind" exists |
| Piece author | a spare exit that pairs; no gate in the piece | a Bottom exit above, a spare Top port below (`docs/pieces.md`) | as (a) |
| New `GenError` | `loops.min is N but ...` (below) | `drops.min is N but ...` | none beyond the key ones |

**(a) The checker takes a loop unchanged.** Its walk marks each `(room, entrance)` once, the trap
search remembers each state, and the map places a room once. What it cannot say is that a loop
made a lock or a gate pointless: walking around one is only more reach to it. So the generator
forbids that itself: both ends of a loop lie behind the same locked doors and gated crossings.

**(b)** The port that must be walled is the lower room's Top exit; walling the upper room's Bottom
exit would remove the drop itself. The checker's trap rule only reports a state with **no** exit,
and its key walk holds everything it ever found. A drop that replaced a tree link could strand a
key above it unreported, so a drop must be an extra link: the way walked before stays open. It
must also never land behind a lock or gate that the room it leaves is not behind.

**(c)** A lock opens only with its key, from the locked side. From the far end the player walks
through without one and the near side stays shut, so it is not a shortcut opened from behind. That
needs a new kind of lock in the game.

**Decision.** Build (a). (b) is the next step and is **not built**: it needs pieces with Top and
Bottom ports, and the shipped pool has none. (c) is not built.

### Loops as built (`dungeon_gen/loops.rs`)

`generator.loops: (min: .., max: ..)` (0 to 4, left out 0 to 0). A number is drawn from the range
and up to that many loops are added, after every room, lock, key, ability and charm is in place.

A loop joins two free exits that pair (rule 3), in two rooms that

- are at least **three tree links** apart, so never neighbours;
- lie behind the **same locked doors and gated crossings**, so no lock or gate can be walked round;
- are **not the boss room**, which is still reached one way;
- are made from pieces that **mark no gate** (arriving by an exit nobody gated would avoid it);

and both rooms keep a free spot to arrive at beside every exit. Two rooms are joined at most once,
and a room with two spare exits may take two loops.

Because a loop is added last and moves nothing, a seed with `loops.min: 0` has the same rooms,
locks, keys, abilities and charms as with `loops` 0 to 0, and takes the same number of attempts; it
only has more exits (an arrival spot beside one of them may move a little). `loops.min` above 0 is
kept by drawing other rooms, as `charms.min` is.

**What the pool needs.** A spare exit: a second one on a dead-end piece that would otherwise be
walled, or a third on a through piece. The shipped pool has few (`room_104`, `room_105` and
`room_115` have three; the rest have one or two), about one spare per dungeon. Measured on it with
the other shipped rules: with `loops: (min: 0, max: 2)`, 22 of seeds 0 to 999 get a loop. With
`(min: 1, max: 2)`, the shipped `attempts: 200` leaves 166 of seeds 0 to 299 with no dungeon; with
`attempts: 10000` seeds 0 to 1999 all get one (309 attempts on average, 2439 at worst, about 8 ms
a seed in a release build and 34 ms in a debug one). More three-exit pieces are what would make
loops common.

## How to read a `GenError`

The first group is refused before any attempt, because no seed could build from the pool or rules.

| Text | Meaning and what to change |
| --- | --- |
| `the generator rules are not valid: ...` | A number in `generator` is out of range; the text names the field. |
| `... is in the pool but has no piece mark` | A room without a mark was passed in `pieces`. |
| `... is in the pool twice` | Two rooms with one id. |
| `... is a piece and also the hub` | Unmark the hub or pass another room as the hub. |
| `the pool has no Start piece` / `no Boss piece` | Mark a room with that role. |
| `the pool is not fit to build from: ...` | `piece::pool_check` found problems (`docs/pieces.md`); each is quoted. |
| `run.ron's hub_room is ..., but the hub given is ...` | `config.hub_room` and the hub passed must be the same room. |
| `the hub ... has no exit to the start room ...` | Give the hub an exit whose target is `start_room`. |
| `rooms.min is N but the pool can fill at most M rooms` | Fewer pieces than `rooms.min` (or `spine.min`): lower it or add Middle pieces. A Start and a Boss piece count once each. |
| `keys.min is 2 but only 1 Key slot exists` | Fewer Key and Any slots than `keys.min` (Boss pieces' slots do not count). Add slots or lower `keys.min`. |
| `loops.min is 2 but the pool has only 3 spare exits ...` | A loop takes two spare exits: exits beyond the one that joins a room, not counting Boss pieces or pieces with gates. Add exits or lower `loops.min`. |
| `charms.min is 2 but only 1 Charm slot exists` | Fewer Charm slots in the pool than `charms.min` (cut down to the charms given); every piece's slots count, the Boss piece's too. Add Charm slots or lower it. Not raised when there are no charm ids. |
| `keys.min is N but a spine of at most M rooms has only ... links to lock` | Raise `spine.max` or lower `keys.min`. |
| `no two pieces in the pool have exits that can be paired` | No Left/Right, Top/Bottom or door/door pair exists among any two pieces, even mirrored. |

The last one comes after the attempts:

`no valid dungeon in N attempts; the last attempt stopped at: ...` quotes what stopped the **last**
attempt, up to six lines and then "and N more". Either the generator stopped by itself or the
checker's `Problem::text` follows:

- `no piece can follow X on the spine`: every unused piece that fits has no exit that pairs with
  X's free ones (or would leave the spine unable to reach the boss).
- `the boss piece X has no exit that pairs with a free exit of Y`: the end of the spine could not
  meet the Boss piece.
- `no room with a slot for Key N can be joined before it`: the lock was drawn but no piece with a
  Key or Any slot can be joined in the part of the dungeon that is open before it. Add more
  dead ends with Key slots next to common ports, or lower `keys`.
- `no room with a slot for Dash can be joined before it` (and the same for any ability): as above for
  an ability a gate needs.
- `no room is left to hold X`: the `rooms.max` count is used up.
- `only N rooms could be joined, and rooms.min is M`: the side branches ran out of pieces that fit.
- `no slot is left for X`: the slots were all taken.
- `charms.min is N but the rooms joined hold only M Charm slots`: this draw of rooms had too few
  Charm slots. Add Charm slots to more pieces, or lower `charms.min`.
- `loops.min is N but the rooms joined allow only M loops`: this draw had too few pairs of spare
  exits that fit the loop rules. Raise `attempts`, add exits to more pieces, or lower `loops.min`.
- Anything else is the dungeon checker's text, which means the plan was built but a rule of
  `docs/dungeon-check.md` failed: read it there. This should not happen; it is a bug if it does.

More attempts help when failures are about luck (a spine that dead-ends); they do not help when the
pool cannot satisfy the rules at all.

## A generated run

`start_run` (`src/game/run_link.rs`, with `src/game/generate_link.rs`) decides whether the run
plays a generated dungeon. The decision is `variety::decide_generation(choice, rules, pool_has_ends)`,
a pure function: F4's **Generate next run** choice (Auto, Never, Always) and `generator.enabled`.

| choice | result |
|---|---|
| Never | the fixed dungeon, whatever the file says |
| Always | generate; if the pool cannot build, the run does not start (below) |
| Auto | generate when `generator.enabled` is on **and** the pool has a Start and a Boss piece; else the fixed dungeon |

The shipped file leaves Auto generating. `tests/shipped_content.rs` pins that, and builds the shipped
pool for seeds 0 to 99 whatever `enabled` says, so CI fails when a room change leaves the pool
unable to build.

**The plan** is made from the room files, never from the live rooms: `world_load::generated::read_sources`
reads every room file (`mirror::room_ids`), keeps the layouts that carry a piece mark, and takes the
hub's layout from its file (falling back to the live hub when there is none). It then calls
`generate_with_charms(pieces, hub, run.ron, rules, charms, run seed)` (`GameState::plan_run`, in
`generate_link.rs`), where `charms` is `findable_charms(catalog)`: the ids in `charms.ron` that are
not `owned_at_start`, sorted. The editor's unsaved drafts are not read: only Save changes what a run
is built from.

**Charms in a run.** The shipped `assets/variety.ron` asks for `charms: (min: 1, max: 2)`. Each charm
the plan lays is in its room's `layout.charms`, so `RoomDraft::build` makes it a charm lying in the
room like one the author placed there: `validate_room_charms` runs on the world, the pickup key takes
it (`docs/charm-editor.md`), picking it up makes it owned and takes it out of every room, and the
run's end gives back the charms owned at the start only. The next run starts from the run seed again,
so the same fixed seed puts the same charm in the same room and the next dungeon has one to find
again. The Preview lists each charm and its room.

**The world** (`world_load::load_world` with `Some(plan)`, built by `world_load/generated.rs`) is the
rewired hub plus the plan's rooms and **nothing else**: every other authored room is absent for the
run. Each planned room is built from a `RoomDraft` made from the plan's layout and the piece's own
enemy and boss placements, read from the piece's file and mirrored with `mirror_document` when the
plan mirrored the piece. It is built with `RoomDraft::build` and `place_boss`, the same calls
`load_extra_rooms` uses, so enemies, bosses, items, charms, puzzles and gates behave exactly as in an
authored room. The `min_tier`, `group` and `chance` filters and the difficulty layer apply as to any
run, and `validate_destinations`, `validate_room_charms` and the terrain look check run on the
generated world. An error names the piece file it came from.

- **Start.** The hub's exit is rewired to the start room (the Start piece, which takes the id
  `start_room` from `run.ron`); `use_exit` takes the arrival from the rebuilt hub's exit, as in a
  flipped run, so the player lands at the start spawn.
- **Clearing.** The Boss piece takes the id `final_boss_room`, so its boss falling clears the run
  as it always did. Every other piece keeps its own id.
- **Kept for the run.** `RunState` holds the plan until the next reset. F5 rebuilds the same rooms
  from it (layouts and ids identical). The hub phase and the result screen after Continue use the
  authored world; the result screen itself still shows the generated one.
- **Never flipped.** A generated run is not a flipped run and mirrors no room by seed: the plan has
  already chosen each piece's side (`mirror_percent`).
- **Resets.** Taken items, opened locks and puzzle state are cleared by the run reset like any
  run's; the same seed builds the same dungeon, whole again.
- **Failure.** When the generator gives no plan (or a file cannot be read) the run does not start:
  the message is `Could not start the run: <GenError>`, the player stays in the hub in the authored
  world, and **no seed is used up**. This only happens with Always (Auto with no Start or no Boss
  piece plays the fixed dungeon). The hub draws the message in a box at the top center
  (`GameState::start_failure`) until the next start or a new Generate next run choice.
- **The editor.** While a run is generated (and on its result screen), F2 and Open room refuse
  (`docs/variety.md`, "The editor during a generated run"). Test room is unaffected.

The preview in the editor (`docs/variety.md`, "Preview generated dungeon") shows what a seed would
build, from the pieces as the editor holds them.

## Manual playtest

1. Start the game; the shipped `assets/variety.ron` already has `generator.enabled: true` and F4
   Generate next run stays on Auto. (To try pieces of your own, make them in the editor and Save.)
2. Walk out of the hub: the run starts. Open the map (M): the rooms are pieces of the pool, not
   First, Second and Boss.
3. Die and start again: a different route (different seed, shown on the result screen and in the
   pause menu as `Seed <hex>`).
4. F4, Run (debug), Seed: tick **Fixed seed** and type the seed from a result screen: the same route
   again. Without the box ticked the next run is different again.
5. Editor, Room tools, Dungeon piece, **Preview generated dungeon**: type the same seed: the same
   map as the run, with the same keys and abilities listed, and under **Charms** each charm lying and
   its room. **Roll next** steps to another seed.
6. During the run press F2: refused, saying to abandon the run or set Generate next run to Never.
7. Abandon from the pause menu, Continue, press F2: the editor opens.
8. Press F5 in the middle of a run: the dungeon stays the same.
9. F4, Generate next run: **Never**. Start a run: the old fixed dungeon is back.
10. Generate next run: **Always** with the pieces' Boss deleted (or the pool removed): the run does
    not start, the player is back at the hub spawn with the reason in a box on screen, and the next
    seed is unchanged.

Charms (after the steps above):

11. Editor, a piece, Add pickup slot, Kind: **Charm**: the dropdown has Charm and the canvas ring shows
    a C. Save.
12. Preview generated dungeon: **Charms** lists a charm and its room. Play that seed (F4, Seed, Fixed
    seed), walk to that room: the charm lies on the floor. Pick it up, open the inventory: it is owned.
13. Die and start again: the charm is gone from the inventory and the next dungeon has another to find.

Side doors (the seeds below have one with the shipped pool; a change to the pieces moves them):

14. Preview generated dungeon with seeds `7C`, `1A` and `30`: a `Key N` tag sits on a link into a side
    branch, and the list puts that key in another room. **Roll next** finds others, less often.
15. Play seed `7C` (F4, Seed, Fixed seed). Walk into the locked exit of Cavern Split without the key:
    it stays shut and says `Locked: needs Key 1`. Take Key 1 in Long Drop, come back: the door opens,
    and the Mending Knot lies in Shard Cache behind it. The map (M) numbers the door until it is open.
16. Set `side_lock_percent: 0.0` in `assets/variety.ron`, restart, preview the same seeds: the same
    rooms, and every `Key N` is back on the way to the boss.

Loops (with `loops` 0 to 0, the shipped value, there are none):

17. In `assets/variety.ron` set `loops: (min: 1, max: 2),` and `attempts: 10000,` in `generator`, and
    restart. Preview generated dungeon, seed `7C`: Two Ways Up and Cinder Den are linked besides the
    way through the tree. **Roll next** a few times: every seed has a loop (a link that closes a ring
    of rooms; it can cross other rooms, and between distant cells it runs behind their boxes).
18. Play seed `7C` (F4, Seed, Fixed seed). Walk to Two Ways Up and take the loop to Cinder Den, then
    back: you arrive beside the exit both times. Map (M): the link has no arrow head.
19. Set `loops: (min: 0, max: 0),` and `attempts: 200,` again and restart: the tree is back.

## Known limits

- Charms: one charm per slot; slots do not gate progress (a charm is never needed); the charms a player
  starts with (`owned_at_start`) are never given; with one findable charm every run finds the same one
  (the shipped `charms.ron` has six, so runs differ).
- Only three shipped pieces carry a Charm slot (`room_102`, `room_106`, `room_107`), so most dungeons
  hold one charm and about one in thirteen holds two (seeds 0 to 299: 278 and 22, `room_102` in three
  of four); `charms.min: 1` makes a dungeon with none be drawn again (at worst 31 attempts in 300 seeds).
- Loops need pieces with spare exits; the shipped pool has few, so they are rare unless `loops.min`
  asks for one, which then needs many more `attempts`.
- A locked shortcut, and locks on loop links, are not built.
- A loop never skips a lock or a gate, so it is a second way round within one stretch, not a way past.
- The map places a room from the first exit that reaches it, so a loop may be drawn as a long line
  behind other rooms' boxes.
- No one-way drops (`docs/gates.md`): every link is two-way.
- A side branch is locked only when a charm or a key lies in it, so how often one is locked depends
  on how many Charm and Key slots the pool has.
- A side door with a later key behind it has to be opened; only one that hides charms (or keys of
  such doors) is a free choice.
- A piece cannot carry a lock or a key (pieces with authored locks and keys are refused by
  `pool_check`): the generator decides what opens what.
- Unused ports become walls: an exit with no neighbour is removed, and so is any gate that names it.
- Physical gates are proved only by the checker's rules (`docs/dungeon-check.md`); the bot that
  searches for inputs comes later, so a gate that is possible on paper may still be hard in play.
- No variants (a piece swapped for another that has the same ports); that is the next prompt.
- A generated run plays no authored room except the hub: the shipped Second room, first room and boss
  room are not in it, and a game with no pieces plays as it always did.
- The editor refuses F2 during a generated run: use Abandon from the pause menu, or F4 Never.
- The plan is read from the saved files, so an unsaved piece is in the preview but not in a run
  until it is saved.
- Failed attempts are common when keys are asked for: the lock and key are placed after the
  spine is drawn, so many attempts stop on `no room with a slot for Key N`. Attempts are cheap: on the
  test pool (2 Start, 2 Boss, 15 Middle pieces) seeds 0 to 1999 needed 2.5 attempts on average and 20
  at worst, against the shipped default of 200.
