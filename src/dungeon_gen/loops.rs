//! Loops (`docs/dungeon-gen.md`): extra two-way links added to the finished tree. The locks, keys,
//! abilities and charms are already where they will be and a loop moves none of them, so a seed
//! has the same rooms with and without loops; only `loops.min` can ask for other rooms.
//!
//! A loop joins two free exits that pair, in two rooms that are at least `MIN_LOOP_DISTANCE`
//! links apart on the tree and lie behind the same locked doors and gated crossings, so it goes
//! around none of them. Neither room is the boss room (the fight is reached one way) or made from
//! a piece that marks a gate (an exit nobody gated would be a way round it).
use super::attempt::Ctx;
use super::demand::barred;
use super::pool::Port;
use super::tree::Tree;
use crate::exit_arrival::{arrival_error, arrival_next_to};

/// The fewest tree links between the two rooms of a loop.
const MIN_LOOP_DISTANCE: usize = 3;

/// A loop that could be made: exit `a_exit` of room `a` to exit `b_exit` of room `b`.
#[derive(Clone, Copy)]
struct Candidate {
    a: usize,
    a_exit: usize,
    b: usize,
    b_exit: usize,
}

/// Draws a count within `loops` and joins up to that many loops. An error says the rooms joined
/// allow fewer than `loops.min`, so the attempt starts over with other rooms.
pub(super) fn add(ctx: &Ctx, tree: &mut Tree, locks: &[usize]) -> Result<(), Vec<String>> {
    let (min, max) = ctx.limits.loops;
    if max == 0 {
        return Ok(());
    }
    let mut rng = ctx.rng("loops", 0);
    let wanted = min + (rng.next_u64() % ((max - min) as u64 + 1)) as usize;
    let mut found = candidates(ctx, tree, locks);
    for place in (1..found.len()).rev() {
        found.swap(place, (rng.next_u64() % (place as u64 + 1)) as usize);
    }
    let mut added = 0;
    for next in found {
        if added == wanted {
            break;
        }
        // An earlier loop may have taken an exit, or joined these two rooms already.
        let open = tree.nodes[next.a].links[next.a_exit].is_none()
            && tree.nodes[next.b].links[next.b_exit].is_none()
            && tree.exit_toward(next.a, next.b).is_none();
        if open
            && arrivals_fit(ctx, tree, next.a, next.a_exit)
            && arrivals_fit(ctx, tree, next.b, next.b_exit)
        {
            tree.join(next.a, next.a_exit, next.b, next.b_exit);
            added += 1;
        }
    }
    if added < min {
        return Err(vec![format!(
            "loops.min is {min} but the rooms joined allow only {added} loop{}",
            if added == 1 { "" } else { "s" }
        )]);
    }
    Ok(())
}

/// Every pair of free exits a loop may join.
fn candidates(ctx: &Ctx, tree: &Tree, locks: &[usize]) -> Vec<Candidate> {
    let zone = zones(ctx, tree, locks);
    let boss = tree.boss();
    let may_loop =
        |room: usize| room != boss && ctx.oriented[tree.nodes[room].piece].gates.is_empty();
    let port = |room: usize, exit: usize| {
        Port::of(&ctx.oriented[tree.nodes[room].piece].layout.exits[exit])
    };
    let mut found = Vec::new();
    for a in (0..tree.len()).filter(|room| may_loop(*room)) {
        for b in (a + 1..tree.len()).filter(|room| may_loop(*room)) {
            if zone[a] != zone[b] || tree.distance(a, b) < MIN_LOOP_DISTANCE {
                continue;
            }
            for a_exit in tree.free_exits(a) {
                for b_exit in tree.free_exits(b) {
                    if port(a, a_exit).pairs_with(port(b, b_exit)) {
                        found.push(Candidate {
                            a,
                            a_exit,
                            b,
                            b_exit,
                        });
                    }
                }
            }
        }
    }
    found
}

/// For every room, the room just past the last locked door or gated crossing on its way from
/// the start (the start itself when there is none). Two rooms with the same answer have nothing
/// shut between them.
fn zones(ctx: &Ctx, tree: &Tree, locks: &[usize]) -> Vec<usize> {
    let mut zone = vec![0; tree.len()];
    let mut pending = vec![0];
    while let Some(room) = pending.pop() {
        for (exit, child) in tree.children(room) {
            zone[child] = if barred(ctx, tree, locks, room, exit, child) {
                child
            } else {
                zone[room]
            };
            pending.push(child);
        }
    }
    zone
}

/// Whether every arrival into `room` still has a spot once its exit `new` is joined too (the
/// player may not arrive inside an open exit), the start room's spawn included. So a loop never
/// costs an attempt.
fn arrivals_fit(ctx: &Ctx, tree: &Tree, room: usize, new: usize) -> bool {
    let source = &ctx.oriented[tree.nodes[room].piece].layout;
    let mut layout = source.clone();
    layout.exits = source
        .exits
        .iter()
        .zip(&tree.nodes[room].links)
        .enumerate()
        .filter(|(exit, (_, link))| *exit == new || link.is_some())
        .map(|(_, (placement, _))| placement.clone())
        .collect();
    (room != 0 || arrival_error(&layout, layout.spawn.into()).is_none())
        && (0..layout.exits.len()).all(|exit| arrival_next_to(&layout, exit).is_ok())
}
