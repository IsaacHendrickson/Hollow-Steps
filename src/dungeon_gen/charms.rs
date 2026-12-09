//! Charms lying in the rooms of a plan (`docs/dungeon-gen.md`). A **Charm slot** of a piece may
//! hold one charm; a charm never gates anything, so nothing here touches the locks, the keys or
//! the checker.
//!
//! One draw per attempt (the stream `charms`): how many charms the dungeon hands out, within the
//! range of `generator.charms`, no more than the Charm slots of the rooms joined and no more than
//! the charms there are to give. Then which charms (all different) and which slots (all
//! different), each a shuffle of the same stream. A charm a piece already holds is not given
//! again. A Charm slot nobody fills is dropped with the rest of the slots.
use std::collections::HashSet;

use super::attempt::Ctx;
use super::tree::Tree;
use crate::particles::Rng;

/// One charm to lie in a room: the room of the tree, the slot of its piece, the charm's id.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Lying {
    pub node: usize,
    pub slot: usize,
    pub charm: String,
}

/// Fisher-Yates, the same shuffle the matching uses.
fn shuffle<T>(items: &mut [T], rng: &mut Rng) {
    for place in (1..items.len()).rev() {
        let other = (rng.next_u64() % (place as u64 + 1)) as usize;
        items.swap(place, other);
    }
}

/// The charms this tree hands out and where they lie. An error says the rooms joined hold fewer
/// Charm slots than `charms.min` asks for, so the attempt starts over with other rooms.
pub(super) fn place(ctx: &Ctx, tree: &Tree) -> Result<Vec<Lying>, Vec<String>> {
    let (min, max) = ctx.limits.charms;
    if max == 0 {
        return Ok(Vec::new());
    }
    let mut slots = Vec::new();
    for (node, room) in tree.nodes.iter().enumerate() {
        let layout = &ctx.oriented[room.piece].layout;
        for (slot, placed) in layout.slots.iter().enumerate() {
            if placed.kind.holds_charm() {
                slots.push((node, slot));
            }
        }
    }
    if slots.len() < min {
        return Err(vec![format!(
            "charms.min is {min} but the rooms joined hold only {} Charm slot{}",
            slots.len(),
            if slots.len() == 1 { "" } else { "s" }
        )]);
    }
    let held: HashSet<&str> = tree
        .nodes
        .iter()
        .flat_map(|room| &ctx.oriented[room.piece].layout.charms)
        .map(|placed| placed.charm.as_str())
        .collect();
    let mut ids: Vec<&String> = ctx
        .charm_ids
        .iter()
        .filter(|id| !held.contains(id.as_str()))
        .collect();

    let top = max.min(slots.len()).min(ids.len());
    let low = min.min(top);
    let mut rng = ctx.rng("charms", 0);
    let count = low + (rng.next_u64() % ((top - low) as u64 + 1)) as usize;
    shuffle(&mut ids, &mut rng);
    shuffle(&mut slots, &mut rng);
    Ok(slots
        .into_iter()
        .zip(ids)
        .take(count)
        .map(|((node, slot), charm)| Lying {
            node,
            slot,
            charm: charm.clone(),
        })
        .collect())
}
