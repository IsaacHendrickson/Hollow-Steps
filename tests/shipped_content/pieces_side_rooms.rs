//! Path scripts for the side-room pieces of the dungeon pool (`assets/rooms/room_115.ron` and on):
//! a corridor with a high door (Hatch Hall) and two dead ends reached by a door (Spike Cellar,
//! Quiet Alcove). Like the other pieces' scripts these name coordinates: a path needs them, and
//! they are the room's own numbers read back from its file. Pressing Up at a door is not played
//! by the replay (`docs/room-tools.md`), so a door is reached when the body stands in it, and the
//! tests also check that the body stands on the ground there.
use hollow_steps::editor::RoomLayout;
use hollow_steps::game::{VIEW_HEIGHT, VIEW_WIDTH};
use hollow_steps::item::{Item, ITEM_SIZE, PICKUP_REACH};
use hollow_steps::piece::PieceRole;
use hollow_steps::room::RoomEdge;
use macroquad::math::Vec2;

use crate::pieces_corridors::{arrival, on_ledge, piece, reach, ticks};
use crate::support::path::*;

pub(crate) const BODY: Vec2 = Vec2::new(32.0, 48.0);

/// The pieces' ledges: the solids that stand clear of the floor, `(x, top, width)`.
fn ledges(room: &RoomLayout) -> Vec<(f32, f32, f32)> {
    let mut found: Vec<_> = room
        .terrain
        .iter()
        .filter(|t| t.1 + t.3 < room.floor_y)
        .map(|t| (t.0, t.1, t.2))
        .collect();
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    found
}

/// Whether a grounded player in the replay is within pickup reach of an item box centered on
/// `at`, by the shipped rule (`item::within_reach`).
pub(crate) fn takes(room: &RoomLayout, from: Arrival, script: &PathScript, at: Vec2) -> bool {
    replay(room, from, script).samples.iter().any(|s| {
        let gap = ((at - s.position).abs() - (ITEM_SIZE + BODY) / 2.0).max(Vec2::ZERO);
        s.grounded && gap.length_squared() <= PICKUP_REACH * PICKUP_REACH
    })
}

/// Which of the room's coins a grounded player in the replay is within pickup reach of.
pub(crate) fn coins_taken(room: &RoomLayout, from: Arrival, script: &PathScript) -> Vec<bool> {
    room.items
        .iter()
        .map(|item| {
            takes(
                room,
                from,
                script,
                Vec2::new(item.position.0, item.position.1),
            )
        })
        .collect()
}

/// A piece's exits that are doors, and the ones on an edge.
pub(crate) fn doors(room: &RoomLayout) -> Vec<usize> {
    (0..room.exits.len())
        .filter(|i| room.exits[*i].door.is_some())
        .collect()
}

mod hatch_hall {
    use super::*;

    const ROOM: u32 = 115;
    const LEFT: usize = 0;
    const RIGHT: usize = 1;
    const DOOR: usize = 2;
    /// The five ledges of the climb, `(x, top, width)`; the last carries the door.
    const STAIR: [(f32, f32, f32); 5] = [
        (448.0, 608.0, 160.0),
        (704.0, 496.0, 160.0),
        (960.0, 384.0, 160.0),
        (1216.0, 272.0, 160.0),
        (1472.0, 160.0, 288.0),
    ];
    /// Ticks of walking from the lip-side of a ledge to the take-off of the next hop, from the
    /// landing spot the previous hop leaves (the middle of each hop's take-off window).
    const HOP_LEADS: [usize; 4] = [78, 79, 79, 78];

    /// One hop up the stair: a full jump out of a walk, walked on, then a rest to settle.
    macro_rules! hop {
        ($lead:expr) => {
            [run_right($lead), jump(120), run_right(60), wait(60)]
        };
    }

    /// Up the stair from the floor beside the Left port: `first` ticks of walking to the first
    /// ledge's foot, then the four hops, then a walk along the top ledge into the door.
    fn climb_from_the_left(first: usize) -> PathScript {
        let mut steps = vec![run_right(first), jump(120), run_right(60), wait(60)];
        for lead in HOP_LEADS {
            steps.extend(hop!(lead));
        }
        steps.extend([run_right(68), wait(30)]);
        PathScript::new(steps)
    }

    /// Up the stair from the Right port: walk under the stair, hop onto the first ledge from its
    /// right side, then the same four hops.
    fn climb_from_the_right() -> PathScript {
        let mut steps = vec![run_left(649), jump(120), run_left(60), wait(60)];
        steps.extend(hop!(21));
        for lead in &HOP_LEADS[1..] {
            steps.extend(hop!(*lead));
        }
        steps.extend([run_right(68), wait(30)]);
        PathScript::new(steps)
    }

    #[test]
    fn it_is_a_middle_piece_of_weight_two_with_a_left_a_right_and_a_door_port_and_no_slot() {
        let room = piece(ROOM);
        let mark = room.piece.expect("room_115 is a piece");
        assert_eq!(mark.role, PieceRole::Middle);
        assert_eq!(mark.weight, 2);
        assert!(room.slots.is_empty());
        assert_eq!(room.exits.len(), 3);
        assert_eq!(room.exits[LEFT].edge, RoomEdge::Left);
        assert_eq!(room.exits[RIGHT].edge, RoomEdge::Right);
        assert_eq!(doors(&room), [DOOR]);
        assert!(room.exits.iter().all(|e| e.locked_by.is_none()));
        assert!(room.items.iter().all(|i| i.item == Item::AmberShard));
        assert!(room.gates.is_empty(), "no ability is needed anywhere");
    }

    #[test]
    fn nothing_in_it_hurts() {
        let room = piece(ROOM);
        assert!(room.hazards.is_empty());
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("assets")
            .join("rooms")
            .join(format!("room_{ROOM}.ron"));
        let document = hollow_steps::editor_files::read_document(&path).expect("the room file");
        assert!(document.enemies.is_empty() && document.boss.is_none());
    }

    #[test]
    fn it_is_two_views_wide_and_taller_than_the_watched_ledge() {
        let room = piece(ROOM);
        assert_eq!(room.bounds.2, 2.0 * VIEW_WIDTH);
        // The Watched Ledge (room_113) is also two views wide: this one differs by its height.
        assert!(room.bounds.3 > piece(113).bounds.3);
        // Two height levels at least, as a room wider than the view needs: the floor and the stair.
        assert_eq!(ledges(&room), STAIR);
    }

    #[test]
    fn every_hop_of_the_climb_is_within_80_percent_of_the_plain_jump() {
        let room = piece(ROOM);
        let reach = reach();
        let mut tops = vec![room.floor_y];
        tops.extend(STAIR.iter().map(|l| l.1));
        let rises: Vec<f32> = tops.windows(2).map(|w| w[0] - w[1]).collect();
        let gaps: Vec<f32> = STAIR
            .windows(2)
            .map(|w| w[1].0 - (w[0].0 + w[0].2))
            .collect();
        let (largest_rise, largest_gap) = (
            rises.iter().cloned().fold(0.0, f32::max),
            gaps.iter().cloned().fold(0.0, f32::max),
        );
        assert_eq!(largest_rise, 112.0);
        assert_eq!(largest_gap, 96.0);
        assert!(largest_rise <= 0.8 * reach.jump_height, "{largest_rise}");
        assert!(largest_gap <= 0.8 * reach.jump_distance, "{largest_gap}");
        // The ledge the door stands on is the highest thing in the room and the way up needs no
        // ability: the scripts below hold none.
        assert_eq!(tops.last(), Some(&160.0));
    }

    #[test]
    fn the_door_is_high_on_the_top_ledge_and_far_from_both_ports() {
        let room = piece(ROOM);
        let (x, y, w, h) = room.exits[DOOR].door.expect("a door");
        let top_ledge = STAIR[4];
        assert_eq!(y + h, top_ledge.1, "the door stands on the top ledge");
        assert!(x >= top_ledge.0 && x + w <= top_ledge.0 + top_ledge.2);
        // Not at floor level, and not near a port: nothing presses it by accident.
        assert!(room.floor_y - (y + h) >= 500.0);
        for port in [LEFT, RIGHT] {
            let zone = room.exits[port].exit().zone(room.rect());
            assert!(
                (zone.center().x - (x + w / 2.0)).abs() >= 256.0,
                "port {port}"
            );
        }
    }

    #[test]
    fn from_the_floor_the_door_is_out_of_sight_so_it_is_found_by_looking_up() {
        let room = piece(ROOM);
        let (_, _, _, h) = room.exits[DOOR].door.unwrap();
        let (_, y, _, _) = room.exits[DOOR].door.unwrap();
        // The camera rests on the floor of the room, so it shows the bottom VIEW_HEIGHT of it.
        let seen_from = room.floor_y - VIEW_HEIGHT;
        assert!(
            y + h < seen_from,
            "the door's foot is above the top of that picture"
        );
        // The foot of the stair is in that picture, with the first shards on it.
        let (_, first_top, _) = STAIR[0];
        assert!(first_top > seen_from);
        let low_coins = room
            .items
            .iter()
            .filter(|i| i.position.1 > seen_from)
            .count();
        assert!(
            low_coins >= 3,
            "{low_coins} shards of the trail show from the floor"
        );
    }

    #[test]
    fn the_door_arrival_is_the_ledge_in_front_of_the_door() {
        let room = piece(ROOM);
        let Arrival::At(point) = arrival(&room, DOOR) else {
            unreachable!()
        };
        let (x, _, w, h) = room.exits[DOOR].door.unwrap();
        assert_eq!(point.x, x + w / 2.0);
        assert_eq!(point.y, STAIR[4].1 - BODY.y / 2.0);
        assert_eq!(h, 72.0);
    }

    #[test]
    fn the_floor_is_walked_from_the_spawn_and_from_either_port_to_the_other_without_a_jump() {
        let room = piece(ROOM);
        let right = PathScript::new([run_right(1100)]);
        let left = PathScript::new([run_left(1100)]);
        assert_reaches(&room, Arrival::Spawn, &right, Target::Exit(RIGHT));
        assert_reaches(&room, Arrival::Spawn, &left, Target::Exit(LEFT));
        assert_reaches(&room, arrival(&room, LEFT), &right, Target::Exit(RIGHT));
        assert_reaches(&room, arrival(&room, RIGHT), &left, Target::Exit(LEFT));
    }

    #[test]
    fn from_the_left_port_the_climb_leads_to_the_door_and_the_player_stands_in_it() {
        let room = piece(ROOM);
        let from = arrival(&room, LEFT);
        let script = climb_from_the_left(178);
        assert_reaches(&room, from, &script, Target::Exit(DOOR));
        let (x, _, w, _) = room.exits[DOOR].door.unwrap();
        assert_reaches(&room, from, &script, on_ledge(x, w, STAIR[4].1));
    }

    #[test]
    fn from_the_right_port_the_climb_leads_to_the_door_and_the_player_stands_in_it() {
        let room = piece(ROOM);
        let from = arrival(&room, RIGHT);
        let script = climb_from_the_right();
        assert_reaches(&room, from, &script, Target::Exit(DOOR));
        let (x, _, w, _) = room.exits[DOOR].door.unwrap();
        assert_reaches(&room, from, &script, on_ledge(x, w, STAIR[4].1));
    }

    #[test]
    fn from_the_spawn_the_same_climb_leads_to_the_door() {
        let room = piece(ROOM);
        let lead = 178 - ticks(room.spawn.0 - 50.0);
        assert_reaches(
            &room,
            Arrival::Spawn,
            &climb_from_the_left(lead),
            Target::Exit(DOOR),
        );
    }

    /// How many take-off leads in `range` still get the whole climb to the door.
    fn window(
        room: &RoomLayout,
        range: std::ops::Range<usize>,
        make: impl Fn(usize) -> PathScript,
    ) -> usize {
        let from = arrival(room, LEFT);
        range
            .filter(|lead| check_reaches(room, from, &make(*lead), Target::Exit(DOOR)).is_ok())
            .count()
    }

    #[test]
    fn every_hop_can_be_taken_off_anywhere_in_a_window_of_over_twenty_ticks_of_walking() {
        let room = piece(ROOM);
        // The first hop, from the floor: leads of walking from the Left port's arrival.
        let first = window(&room, 100..260, climb_from_the_left);
        assert!(first >= 40, "first hop: {first} ticks of take-off");
        // Each later hop, with the others kept at their middle lead (a tick is 1.83 px).
        for k in 0..4 {
            let count = window(&room, 30..130, |lead| {
                let mut steps = vec![run_right(178), jump(120), run_right(60), wait(60)];
                for (i, base) in HOP_LEADS.iter().enumerate() {
                    steps.extend(hop!(if i == k { lead } else { *base }));
                }
                steps.extend([run_right(68), wait(30)]);
                PathScript::new(steps)
            });
            assert!(count >= 25, "hop {}: {count} ticks of take-off", k + 2);
        }
    }

    #[test]
    fn from_the_door_holding_a_direction_walks_down_to_either_port() {
        let room = piece(ROOM);
        let from = arrival(&room, DOOR);
        assert_reaches(
            &room,
            from,
            &PathScript::new([run_left(1200)]),
            Target::Exit(LEFT),
        );
        assert_reaches(
            &room,
            from,
            &PathScript::new([run_right(400)]),
            Target::Exit(RIGHT),
        );
    }

    #[test]
    fn the_shards_are_on_the_climb_and_none_lies_on_the_floor_path() {
        let room = piece(ROOM);
        assert_eq!(room.items.len(), 6);
        // The way along the floor takes none, in either direction.
        let floor = PathScript::new([run_right(1100)]);
        assert!(coins_taken(&room, arrival(&room, LEFT), &floor)
            .iter()
            .all(|taken| !taken));
        let floor = PathScript::new([run_left(1100)]);
        assert!(coins_taken(&room, arrival(&room, RIGHT), &floor)
            .iter()
            .all(|taken| !taken));
        // The climb takes every one, from either port.
        assert_eq!(
            coins_taken(&room, arrival(&room, LEFT), &climb_from_the_left(178)),
            vec![true; 6]
        );
        assert_eq!(
            coins_taken(&room, arrival(&room, RIGHT), &climb_from_the_right()),
            vec![true; 6]
        );
    }
}
