//! Path scripts and fairness checks for the Cinder Den (`assets/rooms/room_121.ron`), the mini-boss
//! piece: a Middle piece whose boss, the Cinder Hound, is in play from tier 1 and holds both exits
//! shut until it falls. Each script is played on the real `Player` by `tests/support/path.rs` on the
//! shipped room, from the arrival of a port, with the boss out of play (the tier-0 room, which is
//! what the replay shows: it plays no enemy and no lock), to the other port and to the slot.
//! Like the other pieces' scripts these name coordinates: a path needs them, and they are the
//! room's own numbers read back from its file. The boss is played too, in `the_hound`: its attacks
//! are stepped on the real definition against a player standing at each arrival.
use std::path::{Path, PathBuf};

use hollow_steps::boss_definition::BossDefinitions;
use hollow_steps::editor_files::read_document;
use hollow_steps::exit_arrival::{arrival_next_to, PLAYER_SIZE};
use hollow_steps::piece::{PieceRole, SlotKind};
use hollow_steps::room::RoomEdge;
use hollow_steps::timestep::FIXED_STEP_SECONDS;
use macroquad::math::{Rect, Vec2};

use crate::pieces_corridors::{arrival, piece, reach, ticks};
use crate::support::path::*;

const ROOM: u32 = 121;
/// The three ledges, `(x, width)`, west to east, all 120 px above the floor.
const WEST: (f32, f32) = (216.0, 240.0);
const DAIS: (f32, f32) = (600.0, 240.0);
const EAST: (f32, f32) = (984.0, 240.0);
const LEDGE_TOP: f32 = 420.0;
/// The slot sits on the dais, 10 px (half an item) above its top.
const SLOT: (f32, f32) = (720.0, 410.0);
/// A step-up jump starts this far from a ledge's face: 34 px short of it, body edge to face.
const SHORT_OF_THE_FACE: f32 = 16.0 + 34.0;

fn assets() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("assets")
}

fn left(room: &hollow_steps::editor::RoomLayout) -> Vec2 {
    arrival_next_to(room, 0).expect("an arrival next to the left port")
}

fn right(room: &hollow_steps::editor::RoomLayout) -> Vec2 {
    arrival_next_to(room, 1).expect("an arrival next to the right port")
}

/// The box a player's center is in while standing on the dais next to the slot.
fn at_the_slot() -> Target {
    Target::area(SLOT.0 - 56.0, LEDGE_TOP - 48.0, 112.0, 48.0)
}

/// Ticks of walking from `from_x` to the take-off point of a step-up onto the ledge whose west
/// face is at `face_x` (the jump starts 34 px short of it).
fn run_up_to_the_west_face(face_x: f32, from_x: f32) -> usize {
    ticks(face_x - SHORT_OF_THE_FACE - from_x)
}

/// The same for a ledge whose east face is at `face_x`, walking left from `from_x`.
fn run_up_to_the_east_face(face_x: f32, from_x: f32) -> usize {
    ticks(from_x - (face_x + SHORT_OF_THE_FACE))
}

mod cinder_den {
    use super::*;

    #[test]
    fn it_is_a_middle_piece_of_weight_2_with_a_left_and_a_right_port_and_one_charm_slot() {
        let room = piece(ROOM);
        let mark = room.piece.expect("a piece");
        assert_eq!((mark.role, mark.weight), (PieceRole::Middle, 2));
        let edges: Vec<RoomEdge> = room.exits.iter().map(|exit| exit.edge).collect();
        assert_eq!(edges, [RoomEdge::Left, RoomEdge::Right]);
        assert!(room.exits.iter().all(|exit| exit.door.is_none()));
        assert!(
            room.exits.iter().all(|exit| exit.locked_by.is_none()),
            "a piece has no locked exit"
        );
        assert_eq!(room.slots.len(), 1);
        assert_eq!(room.slots[0].kind, SlotKind::Charm);
        assert_eq!(room.slots[0].position, SLOT);
        assert!(room.hazards.is_empty(), "no hazard in this piece");
        assert!(room.gates.is_empty(), "no ability gates this piece");
    }

    // ---- the room with the boss out of play (tier 0) ------------------------------------------

    #[test]
    fn from_the_left_port_the_floor_leads_to_the_right_port() {
        let room = piece(ROOM);
        let script = PathScript::new([run_right(ticks(1440.0 - left(&room).x)), wait(5)]);
        assert_reaches(&room, arrival(&room, 0), &script, Target::Exit(1));
    }

    #[test]
    fn from_the_right_port_the_floor_leads_to_the_left_port() {
        let room = piece(ROOM);
        let script = PathScript::new([run_left(ticks(right(&room).x)), wait(5)]);
        assert_reaches(&room, arrival(&room, 1), &script, Target::Exit(0));
    }

    #[test]
    fn from_the_left_port_the_floor_beside_the_dais_is_one_step_up_to_the_slot() {
        let room = piece(ROOM);
        let script = PathScript::new([
            run_right(run_up_to_the_west_face(DAIS.0, left(&room).x)),
            jump(100),
            run_right(100),
            run_right(10),
            wait(90),
        ]);
        assert_reaches(&room, arrival(&room, 0), &script, at_the_slot());
    }

    #[test]
    fn from_the_right_port_the_floor_beside_the_dais_is_one_step_up_to_the_slot() {
        let room = piece(ROOM);
        let script = PathScript::new([
            run_left(run_up_to_the_east_face(DAIS.0 + DAIS.1, right(&room).x)),
            jump(100),
            run_left(100),
            run_left(10),
            wait(90),
        ]);
        assert_reaches(&room, arrival(&room, 1), &script, at_the_slot());
    }

    #[test]
    fn from_the_left_port_the_west_ledge_and_a_hop_lead_to_the_slot() {
        let room = piece(ROOM);
        // The climb lands about 183 px past its take-off point, on the ledge.
        let on_the_ledge = WEST.0 - SHORT_OF_THE_FACE + 183.0;
        let script = PathScript::new([
            run_right(run_up_to_the_west_face(WEST.0, left(&room).x)),
            jump(100),
            run_right(100),
            run_right(ticks(WEST.0 + WEST.1 - 16.0 - on_the_ledge)),
            jump(110),
            run_right(150),
            wait(90),
        ]);
        assert_reaches(&room, arrival(&room, 0), &script, at_the_slot());
    }

    #[test]
    fn from_the_right_port_the_east_ledge_and_a_hop_lead_to_the_slot() {
        let room = piece(ROOM);
        let on_the_ledge = EAST.0 + EAST.1 + SHORT_OF_THE_FACE - 183.0;
        let script = PathScript::new([
            run_left(run_up_to_the_east_face(EAST.0 + EAST.1, right(&room).x)),
            jump(100),
            run_left(100),
            run_left(ticks(on_the_ledge - (EAST.0 + 16.0))),
            jump(110),
            run_left(150),
            wait(90),
        ]);
        assert_reaches(&room, arrival(&room, 1), &script, at_the_slot());
    }

    #[test]
    fn from_the_slot_each_port_is_a_drop_and_a_walk_away() {
        let room = piece(ROOM);
        let on_the_dais = Arrival::At(Vec2::new(SLOT.0, LEDGE_TOP - 24.0));
        let to_the_left = PathScript::new([run_left(ticks(SLOT.0)), wait(5)]);
        assert_reaches(&room, on_the_dais, &to_the_left, Target::Exit(0));
        let to_the_right = PathScript::new([run_right(ticks(1440.0 - SLOT.0)), wait(5)]);
        assert_reaches(&room, on_the_dais, &to_the_right, Target::Exit(1));
    }

    #[test]
    fn walking_along_the_floor_does_not_reach_the_slot() {
        // The control: the target is a place on the dais, not anywhere along the route.
        let room = piece(ROOM);
        let script = PathScript::new([run_right(ticks(1440.0 - left(&room).x))]);
        assert_blocked(&room, arrival(&room, 0), &script, at_the_slot());
    }

    #[test]
    fn no_ability_is_needed_anywhere_in_the_room() {
        // The scripts above hold nothing: no Dash, no Double Jump, no key.
        let room = piece(ROOM);
        let script = PathScript::new([run_right(ticks(1440.0 - left(&room).x))]);
        assert!(script.holds.abilities.is_empty());
        assert!(room.slots.iter().all(|slot| slot.kind != SlotKind::Ability));
    }

    // ---- the numbers ------------------------------------------------------------------------

    #[test]
    fn every_climb_and_every_hop_is_at_most_80_percent_of_the_plain_jump() {
        let room = piece(ROOM);
        let limit_up = 0.8 * reach().jump_height;
        let limit_across = 0.8 * reach().jump_distance;
        for (x, _) in [WEST, DAIS, EAST] {
            let rect = room
                .terrain
                .iter()
                .find(|rect| rect.0 == x)
                .expect("a ledge");
            let climb = room.floor_y - rect.1;
            assert!(
                climb <= limit_up,
                "a climb of {climb} px is over {limit_up}"
            );
        }
        let hops = [(WEST, DAIS), (DAIS, EAST)].map(|(a, b)| b.0 - (a.0 + a.1));
        for hop in hops {
            assert!(
                hop <= limit_across,
                "a hop of {hop} px is over {limit_across}"
            );
        }
        // The largest climb and hop, for the report: 120 px and 144 px.
        assert_eq!(room.floor_y - LEDGE_TOP, 120.0);
        assert_eq!(hops, [144.0, 144.0]);
    }

    #[test]
    fn the_air_under_every_ledge_is_roomy_so_nothing_is_a_pocket() {
        let room = piece(ROOM);
        for rect in &room.terrain {
            let air = room.floor_y - (rect.1 + rect.3);
            assert!(air >= 72.0, "{air} px of air under a ledge at x {}", rect.0);
        }
        assert_eq!(
            room.terrain.len(),
            3,
            "the three ledges are all the terrain"
        );
    }

    #[test]
    fn the_floor_has_a_free_span_in_the_middle_of_two_dais_widths_to_dodge_in() {
        // Nothing overhead between the west and east ledges' inner edges: 528 px, the hound's room.
        let room = piece(ROOM);
        let (west_end, east_start) = (WEST.0 + WEST.1, EAST.0);
        assert!(east_start - west_end >= 528.0);
        let overhead = room
            .terrain
            .iter()
            .filter(|rect| rect.0 + rect.2 > west_end + 144.0 && rect.0 < east_start - 144.0)
            .count();
        assert_eq!(overhead, 1, "only the dais, and it has a floor beneath it");
    }

    #[test]
    fn both_arrival_areas_are_clear_of_terrain_for_two_player_widths() {
        let room = piece(ROOM);
        for at in [left(&room), right(&room)] {
            let area = Rect::new(at.x - 64.0, at.y - 24.0, 128.0, 48.0);
            let touching = room
                .terrain
                .iter()
                .any(|r| area.overlaps(&Rect::new(r.0, r.1, r.2, r.3)));
            assert!(!touching, "terrain near the arrival at {at}");
        }
    }

    // ---- the boss ---------------------------------------------------------------------------

    fn boss_placement() -> hollow_steps::room::BossPlacement {
        read_document(&assets().join("rooms").join(format!("room_{ROOM}.ron")))
            .expect("room_121")
            .boss
            .expect("a boss")
    }

    #[test]
    fn the_boss_is_the_cinder_hound_alone_and_from_tier_1() {
        let document = read_document(&assets().join("rooms").join(format!("room_{ROOM}.ron")))
            .expect("room_121");
        let boss = document.boss.expect("a boss");
        assert_eq!(boss.definition, "Cinder Hound");
        assert!(boss.min_tier >= 1, "out of play at tier 0");
        assert!(document.enemies.is_empty(), "the boss only");
    }

    #[test]
    fn the_boss_starts_in_the_middle_far_from_both_arrivals() {
        let room = piece(ROOM);
        let at = boss_placement().position;
        let boss_at = Vec2::new(at.0, at.1);
        for arrival_at in [left(&room), right(&room)] {
            // At least 20 player widths: no attack's first move reaches the arrival area.
            assert!(
                boss_at.distance(arrival_at) >= 640.0,
                "the boss starts {boss_at}, the arrival is {arrival_at}"
            );
        }
        assert!((boss_at.x - 720.0).abs() < 1.0, "the same from both ports");
    }

    mod the_hound {
        use super::*;

        fn hound() -> hollow_steps::boss_special::BossSpecials {
            let at = boss_placement().position;
            BossDefinitions::load(&assets())
                .expect("the shipped bosses")
                .spawn("Cinder Hound", Vec2::new(at.0, at.1))
                .expect("the Cinder Hound")
        }

        /// Steps the boss like the game does (`update`, then `schedule`) against a player who
        /// stands still at `player`; returns the seconds until the first hurt, if one comes
        /// within `limit` seconds: damage from an action, or the hitbox touching the body.
        fn first_hurt(
            boss: &mut hollow_steps::boss_special::BossSpecials,
            player: Vec2,
            bounds: hollow_steps::player::WorldBounds,
            limit: f32,
        ) -> Option<f32> {
            let body = Rect::new(
                player.x - PLAYER_SIZE.x / 2.0,
                player.y - PLAYER_SIZE.y / 2.0,
                PLAYER_SIZE.x,
                PLAYER_SIZE.y,
            );
            let mut time = 0.0;
            while time < limit {
                let dt = FIXED_STEP_SECONDS;
                let damage = boss.update_with_player_size(dt, player, PLAYER_SIZE, bounds);
                boss.schedule(dt, player, bounds);
                time += dt;
                let top_left = boss.position() - boss.size() / 2.0;
                let touching =
                    Rect::new(top_left.x, top_left.y, boss.size().x, boss.size().y).overlaps(&body);
                if damage > 0 || (touching && boss.contact_damage() > 0) {
                    return Some(time);
                }
            }
            None
        }

        #[test]
        fn nothing_hurts_in_the_first_second_at_either_port() {
            let room = piece(ROOM);
            let bounds = room.world_bounds();
            for player in [left(&room), right(&room)] {
                let mut boss = hound();
                assert_eq!(first_hurt(&mut boss, player, bounds, 1.0), None);
                assert!(
                    boss.active_attack_name().is_none(),
                    "no attack in the first second"
                );
            }
        }

        #[test]
        fn the_first_attack_starts_after_the_pause_so_the_stepper_does_schedule() {
            // The positive control for the test above: the same stepping, a little longer.
            let room = piece(ROOM);
            let mut boss = hound();
            let hurt = first_hurt(&mut boss, left(&room), room.world_bounds(), 3.0);
            assert!(
                boss.active_attack_name().is_some() || hurt.is_some(),
                "an attack started within 3 s"
            );
        }

        #[test]
        fn every_attack_warns_for_half_a_second_before_it_can_hurt_a_player_standing_at_a_port() {
            let room = piece(ROOM);
            let bounds = room.world_bounds();
            for player in [left(&room), right(&room)] {
                for name in ["Pounce", "Lunge", "Quake"] {
                    let mut boss = hound();
                    boss.start_attack(name, player, bounds);
                    assert_eq!(boss.active_attack_name(), Some(name));
                    let hurt = first_hurt(&mut boss, player, bounds, 6.0);
                    assert!(
                        hurt.is_none_or(|seconds| seconds >= 0.5),
                        "{name} hurts after {hurt:?} s at {player}"
                    );
                }
            }
        }

        #[test]
        fn pounce_hurts_a_player_who_stays_in_the_red_strip_only_after_the_warning() {
            let room = piece(ROOM);
            let bounds = room.world_bounds();
            let target = Vec2::new(500.0, 516.0);
            let mut boss = hound();
            boss.start_attack("Pounce", target, bounds);
            let hurt = first_hurt(&mut boss, target, bounds, 3.0).expect("a hit in the strip");
            assert!(hurt >= 0.7, "the strip warns for {hurt} s");
            // Stepping 120 px aside during the warning: the strip is 44 px either side.
            let mut boss = hound();
            boss.start_attack("Pounce", target, bounds);
            let aside = Vec2::new(target.x - 120.0, target.y);
            assert_eq!(first_hurt(&mut boss, aside, bounds, 3.0), None);
        }

        #[test]
        fn quake_hurts_a_player_inside_its_strip_only_after_the_warning_and_not_one_outside() {
            let room = piece(ROOM);
            let bounds = room.world_bounds();
            let boss_x = boss_placement().position.0;
            let mut boss = hound();
            boss.start_attack("Quake", Vec2::new(boss_x + 200.0, 516.0), bounds);
            let inside = Vec2::new(boss_x + 70.0, 516.0);
            let hurt = first_hurt(&mut boss, inside, bounds, 3.0).expect("a hit in the strip");
            assert!(hurt >= 0.8, "the strip warns for {hurt} s");
            let mut boss = hound();
            boss.start_attack("Quake", Vec2::new(boss_x + 200.0, 516.0), bounds);
            let outside = Vec2::new(boss_x + 140.0, 516.0);
            assert_eq!(first_hurt(&mut boss, outside, bounds, 3.0), None);
        }

        #[test]
        fn lunge_hurts_a_player_it_runs_into_only_after_the_warning_and_not_one_who_stepped_aside()
        {
            let room = piece(ROOM);
            let bounds = room.world_bounds();
            let target = Vec2::new(520.0, 516.0);
            let mut boss = hound();
            boss.start_attack("Lunge", target, bounds);
            let hurt = first_hurt(&mut boss, target, bounds, 2.2).expect("a hit on the line");
            assert!(hurt >= 0.6, "the lunge warns for {hurt} s");
            // The hound rests where the player stood; a player 150 px beyond it is not touched.
            let mut boss = hound();
            boss.start_attack("Lunge", target, bounds);
            // Only until the pause is over: the next attack of the cycle then starts by itself.
            let beyond = Vec2::new(target.x - 150.0, target.y);
            assert_eq!(first_hurt(&mut boss, beyond, bounds, 2.2), None);
        }
    }
}
