//! Locks on side branches (`docs/dungeon-gen.md`). The tree arrives with every lock on the spine
//! and a slot for everything. Each lock is then, with `side_lock_percent`, moved to a side link,
//! if one can be found that leaves every key and ability a slot and every side lock something of
//! its own to guard. Nothing but the locks changes here, so the rooms and the charms of a seed
//! are the same at any percentage.
//!
//! A lock is named by the room behind it, as in `demand`, and the list is in number order.
use super::attempt::Ctx;
use super::charms;
use super::demand::{assign, demands};
use super::tree::Tree;

/// The locks of the finished tree, in number order. `locks` are all on the spine.
pub(super) fn place(ctx: &Ctx, tree: &Tree, locks: Vec<usize>) -> Vec<usize> {
    if ctx.side_lock_percent <= 0.0 || locks.is_empty() {
        return locks;
    }
    // An error here is `charms.min` not met: `build` reports it, so leave the locks alone.
    let Ok(lying) = charms::place(ctx, tree) else {
        return locks;
    };
    let charmed: Vec<usize> = lying.iter().map(|charm| charm.node).collect();

    let mut chosen = locks.clone();
    for (index, spine_lock) in locks.into_iter().enumerate() {
        let mut rng = ctx.rng("side-lock", index as u64);
        if f64::from(rng.unit()) * 100.0 >= f64::from(ctx.side_lock_percent) {
            continue;
        }
        let mut links: Vec<usize> = (0..tree.len())
            .filter(|room| !tree.on_spine(*room) && !chosen.contains(room))
            .collect();
        for place in (1..links.len()).rev() {
            links.swap(place, (rng.next_u64() % (place as u64 + 1)) as usize);
        }
        let moved = links.into_iter().find_map(|link| {
            let mut trial: Vec<usize> = chosen
                .iter()
                .copied()
                .filter(|lock| *lock != spine_lock)
                .collect();
            trial.push(link);
            number(tree, &mut trial);
            every_side_lock_guards(ctx, tree, &trial, &charmed).then_some(trial)
        });
        if let Some(moved) = moved {
            chosen = moved;
        }
    }
    chosen
}

/// Sorts locks into the order a player walking out from the start meets them: by the spine room
/// they hang from, at one spine room the side links first and then the spine link onward. A room
/// is added after its parent, so among side links a lock comes before any lock behind it.
fn number(tree: &Tree, locks: &mut [usize]) {
    locks.sort_by_key(|&behind| {
        let onward = tree.on_spine(behind);
        // A spine link is named by its far room, one step on from where the door hangs.
        let hangs = tree.hangs_at(behind) - usize::from(onward);
        (hangs, onward, behind)
    });
}

/// Whether every key and ability still has a slot, and behind every side lock, before the next
/// locked door, some slot is filled: by a charm or by a key.
fn every_side_lock_guards(ctx: &Ctx, tree: &Tree, locks: &[usize], charmed: &[usize]) -> bool {
    let wanted = demands(ctx, tree, locks);
    // The same stream `grow` places with afterwards, so this is where things will lie.
    let Ok(placed) = assign(ctx, tree, &wanted, &mut ctx.rng("place", 0)) else {
        return false;
    };
    let filled: Vec<usize> = placed
        .iter()
        .map(|thing| thing.node)
        .chain(charmed.iter().copied())
        .collect();
    locks
        .iter()
        .filter(|&&lock| !tree.on_spine(lock))
        .all(|&lock| {
            filled
                .iter()
                .any(|&room| nearest_lock(tree, locks, room) == Some(lock))
        })
}

/// The closest locked door on the way back from `room` to the start, as the room behind it.
fn nearest_lock(tree: &Tree, locks: &[usize], mut room: usize) -> Option<usize> {
    loop {
        if locks.contains(&room) {
            return Some(room);
        }
        room = tree.nodes[room].parent?;
    }
}
