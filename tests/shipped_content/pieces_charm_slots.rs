//! Path scripts for the three starter Middle pieces that carry a Charm slot (`room_102`, `room_106`
//! and `room_107`, `docs/pieces.md`). The slot was added with `RoomDraft::add_slot` (kind Charm,
//! dragged to its place) and nothing else in the rooms changed, so what these prove is the slot:
//! it rests on a solid, it is reached from every port by a walk or a few hops of 70 px (within 80%
//! of the plain jump), the hops have roomy windows, and the way back leads out again. The enemies
//! of these rooms are not played by the replay: the geometry is proven here, not the patrol.
//! Like the other pieces' scripts these name coordinates: a path needs them, and they are the
//! rooms' own numbers read back from their files.
use hollow_steps::item::{ITEM_SIZE, PICKUP_REACH};
use hollow_steps::piece::{PieceRole, SlotKind};
use hollow_steps::room_charms::CHARM_SIZE;
use macroquad::math::Vec2;

use crate::pieces_corridors::{arrival, piece, reach, stand, ticks};
use crate::pieces_side_rooms::BODY;
use crate::support::path::*;

/// Whether a grounded player in the replay is within pickup reach of the charm lying at `at`,
/// by the shipped rule (`item::within_reach` with the charm's size).
fn takes_charm(
    room: &hollow_steps::editor::RoomLayout,
    from: Arrival,
    script: &PathScript,
    at: Vec2,
) -> bool {
    replay(room, from, script).samples.iter().any(|s| {
        let gap = ((at - s.position).abs() - (CHARM_SIZE + BODY) / 2.0).max(Vec2::ZERO);
        s.grounded && gap.length_squared() <= PICKUP_REACH * PICKUP_REACH
    })
}

/// How many values of `range` give a script that reaches `target`.
fn window(
    room: &hollow_steps::editor::RoomLayout,
    from: Arrival,
    target: Target,
    range: std::ops::Range<usize>,
    make: impl Fn(usize) -> PathScript,
) -> usize {
    range
        .filter(|n| check_reaches(room, from, &make(*n), target).is_ok())
        .count()
}

/// The room's slots of kind Charm, as centers.
fn charm_slots(room: &hollow_steps::editor::RoomLayout) -> Vec<Vec2> {
    room.slots
        .iter()
        .filter(|slot| slot.kind == SlotKind::Charm)
        .map(|slot| Vec2::new(slot.position.0, slot.position.1))
        .collect()
}

/// Whether the slot's item-sized box rests on the top of a solid (the floor or a ledge): the
/// slot lies on something rather than hanging in the air.
fn rests_on_a_solid(room: &hollow_steps::editor::RoomLayout, slot: Vec2) -> bool {
    let bottom = slot.y + ITEM_SIZE.y / 2.0;
    bottom == room.floor_y
        || room
            .terrain
            .iter()
            .any(|t| (t.0..=t.0 + t.2).contains(&slot.x) && t.1 == bottom)
}

/// The standing place by a slot: the body's center within a step of it, on the surface under it.
fn at(slot: Vec2, surface_top: f32) -> Target {
    stand(slot.x - 24.0, surface_top - BODY.y / 2.0 - 24.0, 48.0, 48.0)
}

/// The no-ability jump rule of the pieces: no step above 80% of the plain jump height.
fn within_a_comfortable_hop(rise: f32) -> bool {
    rise <= 0.8 * reach().jump_height
}

/// Stepping Stones (`room_102`): four stones 120 px wide, each 70 px above or below the last,
/// over a floor where a chaser runs. The slot lies on the last stone, the one by the Right port.
mod stepping_stones {
    use super::*;

    const ROOM: u32 = 102;
    const LEFT: usize = 0;
    const RIGHT: usize = 1;
    /// The four stones, `(x, top, width)`, in order from the Left port.
    const STONES: [(f32, f32, f32); 4] = [
        (200.0, 390.0, 120.0),
        (380.0, 320.0, 120.0),
        (560.0, 390.0, 120.0),
        (740.0, 320.0, 120.0),
    ];
    /// The charm slot's center, on the right half of the last stone.
    const SLOT: Vec2 = Vec2::new(840.0, 310.0);
    /// Ticks of walking before each hop from the Left port, in the middle of each hop's window.
    const LEADS: [usize; 4] = [49, 36, 43, 31];
    /// From the Right port: the walk left to the foot of the third stone, and the walk right to
    /// the last one's foot from the third.
    const BACK_LEAD: usize = 102;
    const ACROSS_LEAD: usize = 15;
    /// The walk along the last stone to the slot.
    const TO_THE_SLOT: usize = 29;

    /// One hop up or down to the next stone, running right: a short hold of the jump key (the
    /// smallest jump rises 82 px, the step is 70), walked on, then a rest to settle.
    macro_rules! hop_right {
        ($lead:expr) => {
            [run_right($lead), jump(10), run_right(60), wait(80)]
        };
    }

    /// Over the four stones from the Left port to the slot.
    fn from_the_left(leads: [usize; 4]) -> PathScript {
        let mut steps = Vec::new();
        for lead in leads {
            steps.extend(hop_right!(lead));
        }
        steps.extend([run_right(TO_THE_SLOT), wait(30)]);
        PathScript::new(steps)
    }

    /// From the Right port: walk left under the last stone, hop onto the third from its right
    /// side, then hop right onto the last and walk to the slot.
    fn from_the_right(back: usize, across: usize) -> PathScript {
        let mut steps = vec![run_left(back), jump(10), run_left(40), wait(80)];
        steps.extend(hop_right!(across));
        steps.extend([run_right(TO_THE_SLOT), wait(30)]);
        PathScript::new(steps)
    }

    fn at_the_slot() -> Target {
        at(SLOT, STONES[3].1)
    }

    #[test]
    fn it_is_still_a_middle_piece_of_weight_three_with_a_left_and_a_right_port_and_one_charm_slot()
    {
        let room = piece(ROOM);
        let mark = room.piece.expect("room_102 is a piece");
        assert_eq!(mark.role, PieceRole::Middle);
        assert_eq!(mark.weight, 3);
        assert_eq!(room.exits.len(), 2);
        assert_eq!(
            room.slots.len(),
            1,
            "no key or ability slot, one charm slot"
        );
        assert_eq!(charm_slots(&room), [SLOT]);
        let kind = room.slots[0].kind;
        assert!(kind.holds_charm() && !kind.holds_key() && !kind.holds_ability());
    }

    #[test]
    fn the_slot_rests_on_the_last_stone_clear_of_its_shard() {
        let room = piece(ROOM);
        assert!(rests_on_a_solid(&room, SLOT));
        let (x, top, width) = STONES[3];
        assert!((x..=x + width).contains(&SLOT.x) && SLOT.y + ITEM_SIZE.y / 2.0 == top);
        for stone in STONES {
            assert!(
                room.terrain.contains(&(stone.0, stone.1, stone.2, 20.0)),
                "{stone:?}"
            );
        }
        // The shard of the last stone lies on its left half, a body's width from the slot.
        let shard = room
            .items
            .iter()
            .map(|i| Vec2::new(i.position.0, i.position.1))
            .filter(|p| (x..=x + width).contains(&p.x))
            .collect::<Vec<_>>();
        assert_eq!(shard.len(), 1);
        assert!((SLOT.x - shard[0].x).abs() >= BODY.x);
    }

    #[test]
    fn every_hop_is_within_80_percent_of_the_plain_jump_height() {
        let room = piece(ROOM);
        assert!(within_a_comfortable_hop(room.floor_y - STONES[0].1));
        for pair in STONES.windows(2) {
            assert_eq!((pair[0].1 - pair[1].1).abs(), 70.0);
            assert!(within_a_comfortable_hop((pair[0].1 - pair[1].1).abs()));
        }
    }

    #[test]
    fn from_the_left_port_four_hops_lead_to_the_slot_and_a_plain_walk_does_not() {
        let room = piece(ROOM);
        let from = arrival(&room, LEFT);
        let script = from_the_left(LEADS);
        assert_reaches(&room, from, &script, at_the_slot());
        assert!(takes_charm(&room, from, &script, SLOT));
        let walk = PathScript::new([run_right(ticks(900.0))]);
        assert_blocked(&room, from, &walk, at_the_slot());
        assert!(!takes_charm(&room, from, &walk, SLOT));
    }

    #[test]
    fn from_the_right_port_the_third_stone_and_one_hop_lead_to_the_slot() {
        let room = piece(ROOM);
        let from = arrival(&room, RIGHT);
        let script = from_the_right(BACK_LEAD, ACROSS_LEAD);
        assert_reaches(&room, from, &script, at_the_slot());
        assert!(takes_charm(&room, from, &script, SLOT));
        let walk = PathScript::new([run_left(ticks(900.0))]);
        assert_blocked(&room, from, &walk, at_the_slot());
    }

    #[test]
    fn every_hop_has_a_roomy_window_in_its_take_off() {
        let room = piece(ROOM);
        let left = arrival(&room, LEFT);
        for hop in 0..4 {
            let count = window(&room, left, at_the_slot(), 0..160, |lead| {
                let mut leads = LEADS;
                leads[hop] = lead;
                from_the_left(leads)
            });
            assert!(count >= 25, "hop {hop}: {count} ticks");
        }
        let right = arrival(&room, RIGHT);
        let back = window(&room, right, at_the_slot(), 0..300, |lead| {
            from_the_right(lead, ACROSS_LEAD)
        });
        let across = window(&room, right, at_the_slot(), 0..100, |lead| {
            from_the_right(BACK_LEAD, lead)
        });
        assert!(back >= 20 && across >= 20, "{back} and {across} ticks");
    }

    #[test]
    fn from_the_slot_a_walk_either_way_leads_out_through_a_port() {
        let room = piece(ROOM);
        let slot = Arrival::At(Vec2::new(SLOT.x, STONES[3].1 - BODY.y / 2.0));
        let right = PathScript::new([run_right(ticks(300.0)), wait(30)]);
        assert_reaches(&room, slot, &right, Target::Exit(RIGHT));
        let left = PathScript::new([run_left(ticks(1000.0)), wait(30)]);
        assert_reaches(&room, slot, &left, Target::Exit(LEFT));
    }
}

/// Shard Cache (`room_106`), a dead end: the Key slot on the floor, the Any slot on the high
/// shelf and, new, the Charm slot in the far corner of the floor, behind the patrol and the
/// Key slot. The only port is on the left.
mod shard_cache {
    use super::*;

    const ROOM: u32 = 106;
    const PORT: usize = 0;
    /// The Key slot, the Any slot and the Charm slot, as centers.
    const KEY: Vec2 = Vec2::new(790.0, 450.0);
    const ANY: Vec2 = Vec2::new(780.0, 320.0);
    const SLOT: Vec2 = Vec2::new(920.0, 450.0);
    /// The two shelves: the way over the patrol.
    const LOW_SHELF: (f32, f32, f32) = (480.0, 390.0, 120.0);
    const HIGH_SHELF: (f32, f32, f32) = (700.0, 330.0, 160.0);

    fn at_the_slot() -> Target {
        at(SLOT, 460.0)
    }

    #[test]
    fn it_is_still_a_dead_end_with_its_key_and_any_slots_and_one_charm_slot() {
        let room = piece(ROOM);
        let mark = room.piece.expect("room_106 is a piece");
        assert_eq!(mark.role, PieceRole::Middle);
        assert_eq!(mark.weight, 2);
        assert_eq!(room.exits.len(), 1, "a dead end: one port");
        let slots: Vec<_> = room
            .slots
            .iter()
            .map(|s| (s.kind, Vec2::new(s.position.0, s.position.1)))
            .collect();
        assert_eq!(
            slots,
            [
                (SlotKind::Key, KEY),
                (SlotKind::Any, ANY),
                (SlotKind::Charm, SLOT)
            ]
        );
    }

    #[test]
    fn the_slot_rests_on_the_floor_at_the_far_end_past_the_key_slot() {
        let room = piece(ROOM);
        assert!(rests_on_a_solid(&room, SLOT));
        assert_eq!(SLOT.y + ITEM_SIZE.y / 2.0, room.floor_y);
        let key = room.slots.iter().find(|s| s.kind == SlotKind::Key).unwrap();
        assert!(
            charm_slots(&room)[0].x - key.position.0 >= 2.0 * ITEM_SIZE.x,
            "apart from the Key slot"
        );
        // Clear of the right wall by a body's width, so a player can stand beside it.
        assert!(room.bounds.2 - SLOT.x >= BODY.x);
        for solid in [LOW_SHELF, HIGH_SHELF] {
            assert!(room.terrain.contains(&(solid.0, solid.1, solid.2, 20.0)));
        }
    }

    #[test]
    fn from_the_port_a_walk_along_the_floor_leads_to_the_slot() {
        let room = piece(ROOM);
        let from = arrival(&room, PORT);
        let script = PathScript::new([run_right(ticks(900.0)), wait(30)]);
        assert_reaches(&room, from, &script, at_the_slot());
        assert!(takes_charm(&room, from, &script, SLOT));
        let idle = PathScript::new([wait(600)]);
        assert_blocked(&room, from, &idle, at_the_slot());
    }

    #[test]
    fn the_walk_has_a_roomy_window_it_only_has_to_be_long_enough() {
        let room = piece(ROOM);
        let from = arrival(&room, PORT);
        let count = window(&room, from, at_the_slot(), 0..700, |run| {
            PathScript::new([run_right(run), wait(30)])
        });
        assert!(count >= 100, "{count} ticks");
    }

    #[test]
    fn from_the_slot_the_way_back_leads_through_the_port() {
        let room = piece(ROOM);
        let slot = Arrival::At(Vec2::new(SLOT.x, room.floor_y - BODY.y / 2.0));
        let script = PathScript::new([run_left(ticks(950.0)), wait(30)]);
        assert_reaches(&room, slot, &script, Target::Exit(PORT));
    }
}

/// Watch Ledge (`room_107`), a dead end: a climb of three hops of 70 px to a long ledge. The Key
/// slot lies on the ledge and the Charm slot, new, at its far end by the wall.
mod watch_ledge {
    use super::*;

    const ROOM: u32 = 107;
    const PORT: usize = 0;
    const KEY: Vec2 = Vec2::new(860.0, 240.0);
    const SLOT: Vec2 = Vec2::new(932.0, 240.0);
    /// The three ledges of the climb, `(x, top, width)`; the last is the long one.
    const LEDGES: [(f32, f32, f32); 3] = [
        (520.0, 390.0, 100.0),
        (650.0, 320.0, 100.0),
        (770.0, 250.0, 190.0),
    ];
    /// Ticks of walking before each hop, in the middle of each hop's window.
    const LEADS: [usize; 3] = [223, 16, 12];
    /// The walk along the long ledge to the slot.
    const TO_THE_SLOT: usize = 120;

    fn climb(leads: [usize; 3]) -> PathScript {
        let mut steps = Vec::new();
        for lead in leads {
            steps.extend([run_right(lead), jump(10), run_right(60), wait(80)]);
        }
        steps.extend([run_right(TO_THE_SLOT), wait(30)]);
        PathScript::new(steps)
    }

    fn at_the_slot() -> Target {
        at(SLOT, LEDGES[2].1)
    }

    #[test]
    fn it_is_still_a_dead_end_with_its_key_slot_and_one_charm_slot() {
        let room = piece(ROOM);
        let mark = room.piece.expect("room_107 is a piece");
        assert_eq!(mark.role, PieceRole::Middle);
        assert_eq!(mark.weight, 2);
        assert_eq!(room.exits.len(), 1, "a dead end: one port");
        let slots: Vec<_> = room
            .slots
            .iter()
            .map(|s| (s.kind, Vec2::new(s.position.0, s.position.1)))
            .collect();
        assert_eq!(slots, [(SlotKind::Key, KEY), (SlotKind::Charm, SLOT)]);
    }

    #[test]
    fn the_slot_rests_at_the_far_end_of_the_long_ledge_apart_from_the_key_slot() {
        let room = piece(ROOM);
        assert!(rests_on_a_solid(&room, SLOT));
        let (x, top, width) = LEDGES[2];
        assert!((x..=x + width).contains(&SLOT.x) && SLOT.y + ITEM_SIZE.y / 2.0 == top);
        let key = room.slots.iter().find(|s| s.kind == SlotKind::Key).unwrap();
        assert!(charm_slots(&room)[0].x - key.position.0 >= 2.0 * ITEM_SIZE.x);
        assert!(
            x + width - SLOT.x >= BODY.x / 2.0,
            "the ledge holds a body at it"
        );
        for ledge in LEDGES {
            assert!(room.terrain.contains(&(ledge.0, ledge.1, ledge.2, 20.0)));
        }
    }

    #[test]
    fn every_hop_is_within_80_percent_of_the_plain_jump_height() {
        let room = piece(ROOM);
        assert!(within_a_comfortable_hop(room.floor_y - LEDGES[0].1));
        for pair in LEDGES.windows(2) {
            assert_eq!(pair[0].1 - pair[1].1, 70.0);
            assert!(within_a_comfortable_hop(pair[0].1 - pair[1].1));
        }
    }

    #[test]
    fn from_the_port_three_hops_lead_to_the_slot_and_a_plain_walk_does_not() {
        let room = piece(ROOM);
        let from = arrival(&room, PORT);
        let script = climb(LEADS);
        assert_reaches(&room, from, &script, at_the_slot());
        assert!(takes_charm(&room, from, &script, SLOT));
        let walk = PathScript::new([run_right(ticks(900.0))]);
        assert_blocked(&room, from, &walk, at_the_slot());
        assert!(!takes_charm(&room, from, &walk, SLOT));
    }

    #[test]
    fn every_hop_has_a_roomy_window_in_its_take_off() {
        let room = piece(ROOM);
        let from = arrival(&room, PORT);
        for hop in 0..3 {
            let count = window(&room, from, at_the_slot(), 0..300, |lead| {
                let mut leads = LEADS;
                leads[hop] = lead;
                climb(leads)
            });
            assert!(count >= 20, "hop {hop}: {count} ticks");
        }
        // The walk along the ledge only has to be long enough: the wall holds the player.
        let run = window(&room, from, at_the_slot(), 0..300, |run| {
            let mut steps = Vec::new();
            for lead in LEADS {
                steps.extend([run_right(lead), jump(10), run_right(60), wait(80)]);
            }
            steps.extend([run_right(run), wait(30)]);
            PathScript::new(steps)
        });
        assert!(run >= 100, "{run} ticks");
    }

    #[test]
    fn from_the_slot_a_walk_left_steps_down_and_leads_through_the_port() {
        let room = piece(ROOM);
        let slot = Arrival::At(Vec2::new(SLOT.x, LEDGES[2].1 - BODY.y / 2.0));
        let script = PathScript::new([run_left(ticks(1100.0)), wait(30)]);
        assert_reaches(&room, slot, &script, Target::Exit(PORT));
    }
}
