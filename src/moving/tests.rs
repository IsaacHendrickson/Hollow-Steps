//! Moving platforms on rooms built in code: the path and its clock, carrying and pushing the
//! real `Player`, and the room-file checks. The room is 960 wide with its floor at 460; the
//! player is 32 by 48.
use macroquad::math::{Rect, Vec2};

use super::*;
use crate::player::PlayerInput;
use crate::puzzle::RoomPuzzles;
use crate::room::test_rooms;
use crate::timestep::FIXED_STEP_SECONDS;

const DT: f32 = FIXED_STEP_SECONDS;
/// The spawn is out of the way in the far corner.
const EMPTY_ROOM: &str =
    "(bounds: (0.0, 0.0, 960.0, 500.0), floor_y: 460.0, spawn: (900.0, 436.0), items: [], exits: [])";
/// A platform that starts at (200, 300), 64 wide.
const START: (f32, f32, f32, f32) = (200.0, 300.0, 64.0, 16.0);

fn empty() -> RoomLayout {
    ron::from_str(EMPTY_ROOM).unwrap()
}

fn platform(to: (f32, f32), speed: f32, pause_seconds: f32) -> MovingPlatformPlacement {
    MovingPlatformPlacement {
        rect: START,
        to,
        speed,
        pause_seconds,
    }
}

fn room_with(mover: MovingPlatformPlacement) -> RoomLayout {
    let mut room = empty();
    room.movers = vec![mover];
    room.validate_geometry().unwrap();
    room
}

struct World {
    puzzles: RoomPuzzles,
    terrain: Terrain,
    bounds: WorldBounds,
    player: Player,
}

impl World {
    /// The room being played, with the player's center at `at`.
    fn new(room: &RoomLayout, at: (f32, f32)) -> Self {
        let bounds = room.world_bounds();
        let mut player = Player::new(Vec2::ZERO, Default::default());
        player.place_at(at.into(), bounds);
        Self {
            puzzles: RoomPuzzles::from_layout(room),
            terrain: Terrain::from_tuples(&room.terrain),
            bounds,
            player,
        }
    }

    fn step(&mut self, input: PlayerInput, delta_seconds: f32) {
        self.puzzles.step_player(
            &mut self.player,
            input,
            delta_seconds,
            self.bounds,
            &self.terrain,
        );
    }

    fn idle(&mut self, ticks: u32) {
        for _ in 0..ticks {
            self.step(PlayerInput::default(), DT);
        }
    }

    fn mover(&self) -> Rect {
        self.puzzles.movers()[0].rect()
    }

    fn at(&self) -> Vec2 {
        self.player.position()
    }

    /// The player's feet are on the platform's top.
    fn riding(&self) -> bool {
        let feet = self.at().y + self.player.size().y / 2.0;
        self.player.is_grounded() && (feet - self.mover().y).abs() < 0.01
    }
}

/// A player standing on the middle of the platform where it starts.
fn rider(room: &RoomLayout) -> World {
    let (x, y, w, _) = room.movers[0].rect;
    World::new(room, (x + w / 2.0, y - 24.0))
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.05
}

#[test]
fn it_follows_its_path_and_waits_at_each_end() {
    // 120 px at 120 px/s: a second each way, half a second at each end.
    let room = room_with(platform((320.0, 300.0), 120.0, 0.5));
    let mut world = World::new(&room, (900.0, 436.0));
    let mut tick = 0;
    for (at, x) in [
        (60, 260.0),
        (120, 320.0),
        (180, 320.0),
        (240, 260.0),
        (300, 200.0),
        (360, 200.0),
        (420, 260.0),
    ] {
        world.idle(at - tick);
        tick = at;
        assert!(close(world.mover().x, x), "tick {at}: {}", world.mover().x);
        assert_eq!(world.mover().y, 300.0);
    }
}

#[test]
fn without_a_pause_it_turns_straight_round() {
    let room = room_with(platform((320.0, 300.0), 120.0, 0.0));
    let mut world = World::new(&room, (900.0, 436.0));
    world.idle(150);
    assert!(close(world.mover().x, 290.0), "{}", world.mover().x);
}

#[test]
fn the_same_ticks_give_the_same_positions() {
    let room = room_with(platform((500.0, 200.0), 170.0, 0.3));
    let (mut a, mut b) = (rider(&room), rider(&room));
    for _ in 0..1500 {
        a.idle(1);
        b.idle(1);
        assert_eq!(a.mover(), b.mover());
        assert_eq!(a.at(), b.at());
    }
}

#[test]
fn a_rider_is_carried_up_down_and_sideways_and_keeps_their_place() {
    for to in [
        (200.0, 120.0),
        (200.0, 420.0),
        (600.0, 300.0),
        (520.0, 140.0),
    ] {
        for speed in [20.0, 300.0] {
            let room = room_with(platform(to, speed, 0.25));
            let mut world = rider(&room);
            let offset = world.at().x - world.mover().x;
            // Long enough for several cycles of the fast one.
            for tick in 0..3000 {
                world.idle(1);
                assert!(world.riding(), "to {to:?} at {speed}, tick {tick}");
                assert!(close(world.at().x - world.mover().x, offset));
            }
        }
    }
}

#[test]
fn jumping_off_keeps_the_players_own_speed() {
    let room = room_with(platform((600.0, 300.0), 120.0, 0.0));
    let mut world = rider(&room);
    world.idle(30);
    let jump = PlayerInput {
        jump_pressed: true,
        jump_held: true,
        ..PlayerInput::default()
    };
    let held = PlayerInput {
        jump_held: true,
        ..PlayerInput::default()
    };
    // The same jump from the floor of a room with no platform.
    let mut still = World::new(&empty(), (500.0, 436.0));
    still.idle(30);
    world.step(jump, DT);
    still.step(jump, DT);
    assert_eq!(world.player.velocity(), still.player.velocity());

    let (x, platform_x) = (world.at().x, world.mover().x);
    for _ in 0..30 {
        world.step(held, DT);
        still.step(held, DT);
    }
    assert_eq!(world.player.velocity(), still.player.velocity());
    assert_eq!(world.at().x, x, "the platform's speed stays behind");
    assert!(
        world.mover().x > platform_x + 25.0,
        "it goes on without them"
    );
}

/// A solid above the platform's path that leaves no room for a rider at the far end.
fn under_a_ceiling() -> RoomLayout {
    let mut room = empty();
    room.terrain = vec![(150.0, 150.0, 200.0, 20.0)];
    room.movers = vec![platform((200.0, 190.0), 120.0, 0.5)];
    room.validate_geometry().unwrap();
    room
}

#[test]
fn a_squeeze_against_a_ceiling_holds_the_platform_and_does_not_hurt() {
    let mut world = rider(&under_a_ceiling());
    let health = world.player.health().clone();
    world.idle(240);
    // The player's head is under the solid (y 170) and their feet 48 px below it.
    let held = world.mover();
    assert!(held.y >= 218.0 - 0.01 && held.y < 219.1, "{held:?}");
    for _ in 0..600 {
        world.idle(1);
        assert_eq!(world.mover(), held, "it waits");
        assert!(world.riding());
    }
    assert!(!world.terrain.overlaps_body(world.at(), world.player.size()));
    assert_eq!(world.player.health(), &health);

    // Stepping off lets it go on: it gets to the far end.
    let walk = PlayerInput {
        move_axis: 1.0,
        ..PlayerInput::default()
    };
    for _ in 0..40 {
        world.step(walk, DT);
    }
    let mut highest = world.mover().y;
    for _ in 0..240 {
        world.idle(1);
        highest = highest.min(world.mover().y);
    }
    assert!(close(highest, 190.0), "{highest}");
}

#[test]
fn it_waits_over_a_player_it_would_press_into_the_floor() {
    let mut room = empty();
    room.movers = vec![MovingPlatformPlacement {
        rect: (400.0, 300.0, 64.0, 16.0),
        to: (400.0, 440.0),
        speed: 100.0,
        pause_seconds: 0.0,
    }];
    let mut world = World::new(&room, (432.0, 436.0));
    world.idle(150);
    let held = world.mover();
    assert!(
        held.bottom() <= 412.0 + 0.01 && held.bottom() > 411.0,
        "{held:?}"
    );
    world.idle(120);
    assert_eq!(world.mover(), held);
    assert_eq!(world.at(), Vec2::new(432.0, 436.0));
}

#[test]
fn from_the_side_it_pushes_the_player_along_and_waits_at_a_wall() {
    let mut room = empty();
    room.terrain = vec![(500.0, 400.0, 40.0, 60.0)];
    room.movers = vec![MovingPlatformPlacement {
        rect: (200.0, 430.0, 64.0, 16.0),
        to: (436.0, 430.0),
        speed: 100.0,
        pause_seconds: 3.0,
    }];
    room.validate_geometry().unwrap();
    let mut world = World::new(&room, (330.0, 436.0));
    world.idle(90);
    assert!(close(world.at().x, world.mover().right() + 16.0));
    assert!(world.player.is_grounded());
    world.idle(300);
    // Against the wall at x 500: the player is 32 wide, so the platform stops short of 468.
    // It waits within one tick's travel of the wall.
    assert!(
        world.at().x > 483.0 && world.at().x <= 484.0,
        "{:?}",
        world.at()
    );
    assert!(world.mover().right() <= 468.0 + 0.01);
    assert!(!world.terrain.overlaps_body(world.at(), world.player.size()));
}

#[test]
fn from_below_it_picks_up_a_player_in_its_way() {
    let room = room_with(platform((200.0, 100.0), 150.0, 1.0));
    // Over the platform's path, not yet on it: standing on a ledge beside it.
    let mut room = room;
    room.terrain = vec![(264.0, 200.0, 100.0, 20.0)];
    let mut world = World::new(&room, (270.0, 176.0));
    world.idle(1);
    assert!(world.player.is_grounded());
    world.idle(150);
    assert!(world.riding());
    assert!(world.at().y < 150.0, "{:?}", world.at());
}

#[test]
fn coming_down_it_stops_a_rise_and_sends_the_player_back_down() {
    let room = room_with(MovingPlatformPlacement {
        rect: (400.0, 250.0, 64.0, 16.0),
        to: (400.0, 380.0),
        speed: 300.0,
        pause_seconds: 0.0,
    });
    let mut world = World::new(&room, (432.0, 436.0));
    world.idle(1);
    let jump = PlayerInput {
        jump_pressed: true,
        jump_held: true,
        ..PlayerInput::default()
    };
    world.step(jump, DT);
    let mut met = false;
    for _ in 0..30 {
        world.idle(1);
        let head = world.at().y - 24.0;
        assert!(head >= world.mover().bottom() - 0.01 || world.at().x != 432.0);
        met |= (head - world.mover().bottom()).abs() < 3.0;
    }
    assert!(met);
}

#[test]
fn a_zero_or_a_useless_delta_moves_nothing() {
    let room = room_with(platform((600.0, 300.0), 300.0, 0.0));
    let mut world = rider(&room);
    world.idle(10);
    let (mover, at) = (world.mover(), world.at());
    for delta in [0.0, -1.0, f32::NAN, f32::INFINITY] {
        world.step(PlayerInput::default(), delta);
        assert_eq!((world.mover(), world.at()), (mover, at), "{delta}");
    }
}

#[test]
fn a_huge_delta_is_cut_short_and_never_passes_through_the_player() {
    let room = room_with(platform((600.0, 300.0), 300.0, 0.0));
    let mut world = World::new(&room, (300.0, 436.0));
    world.step(PlayerInput::default(), 1.0e9);
    let went = world.mover().x - 200.0;
    assert!(close(went, 300.0 * MAX_TICK_SECONDS), "{went}");

    // A ceiling squeeze in one huge tick is still a squeeze.
    let mut squeezed = rider(&under_a_ceiling());
    for _ in 0..20 {
        squeezed.step(PlayerInput::default(), 1.0e9);
    }
    assert!(!squeezed
        .terrain
        .overlaps_body(squeezed.at(), squeezed.player.size()));
    assert!(squeezed.mover().y >= 218.0 - 0.01);
}

#[test]
fn play_does_not_change_the_layout() {
    let room_layout = room_with(platform((600.0, 200.0), 200.0, 0.1));
    let [mut room, _, _] = test_rooms();
    let mut layout = RoomLayout::from_room(&room);
    layout.movers = room_layout.movers.clone();
    layout.apply(&mut room).unwrap();
    let bounds = room.world_bounds();
    let mut player = Player::new(Vec2::ZERO, Default::default());
    player.place_at(Vec2::new(232.0, 276.0), bounds);
    for _ in 0..100 {
        room.puzzles.step_player(
            &mut player,
            PlayerInput::default(),
            DT,
            bounds,
            &room.terrain,
        );
    }
    assert_ne!(room.puzzles.movers()[0].rect().x, 200.0, "it moved");
    assert_eq!(RoomLayout::from_room(&room), layout);
    room.puzzles.reset_movers();
    assert_eq!(room.puzzles.movers()[0].rect().x, 200.0);
}

#[test]
fn it_round_trips_through_ron_and_older_files_load() {
    let room = room_with(platform((600.0, 200.0), 120.0, 1.5));
    let text = ron::to_string(&room).unwrap();
    assert!(text.contains("movers"), "{text}");
    assert_eq!(ron::from_str::<RoomLayout>(&text).unwrap(), room);

    let older = empty();
    assert!(older.movers.is_empty());
    assert!(!ron::to_string(&older).unwrap().contains("movers"));
    let unknown = text.replace("pause_seconds", "wait");
    assert!(ron::from_str::<RoomLayout>(&unknown).is_err());
}

fn refused(change: impl Fn(&mut RoomLayout)) -> String {
    let mut room = room_with(platform((600.0, 300.0), 100.0, 1.0));
    change(&mut room);
    room.validate_geometry()
        .expect_err("the change must be refused")
}

#[test]
fn every_rule_is_checked_and_named() {
    type Change = fn(&mut RoomLayout);
    let cases: [(Change, &str); 20] = [
        (|r| r.movers[0].rect.0 = f32::NAN, "finite"),
        (|r| r.movers[0].to.1 = f32::INFINITY, "finite"),
        (|r| r.movers[0].rect.2 = 7.0, "at least 8"),
        (|r| r.movers[0].rect.3 = 7.0, "at least 8"),
        (|r| r.movers[0].speed = 19.0, "speed"),
        (|r| r.movers[0].speed = 301.0, "speed"),
        (|r| r.movers[0].speed = f32::NAN, "speed"),
        (|r| r.movers[0].pause_seconds = -0.1, "pause"),
        (|r| r.movers[0].pause_seconds = 3.1, "pause"),
        (|r| r.movers[0].rect.0 = -1.0, "inside the room"),
        (|r| r.movers[0].to.0 = 900.0, "inside the room"),
        (|r| r.movers[0].to.1 = -1.0, "inside the room"),
        (|r| r.movers[0].to = (215.0, 300.0), "at least 16 px long"),
        (|r| r.movers[0].to.1 = 450.0, "floor"),
        (|r| r.spawn = (400.0, 300.0), "spawn"),
        (|r| r.terrain = vec![(400.0, 290.0, 20.0, 40.0)], "terrain"),
        (
            |r| {
                r.breakables = vec![ron::from_str("(rect:(400,290,20,40),hits:1)").unwrap()];
            },
            "breakable wall",
        ),
        (
            |r| {
                r.switches = vec![ron::from_str("(rect:(40,40,24,24),id:1)").unwrap()];
                r.barriers = vec![ron::from_str("(rect:(400,290,20,40),switch:1)").unwrap()];
            },
            "barrier",
        ),
        (
            |r| {
                r.crumbles = vec![ron::from_str(
                    "(rect:(400,300,64,16),delay_seconds:0.5,respawn_seconds:3.0)",
                )
                .unwrap()];
            },
            "crumbling platform",
        ),
        // Only the diagonal between two clear ends crosses it.
        (
            |r| {
                r.movers[0].to = (600.0, 100.0);
                r.terrain = vec![(420.0, 195.0, 20.0, 20.0)];
            },
            "terrain",
        ),
    ];
    for (change, expected) in cases {
        let error = refused(change);
        assert!(error.contains(expected), "{expected}: {error}");
    }
}

#[test]
fn the_limits_and_a_touch_are_allowed() {
    for (speed, pause) in [(MIN_SPEED, 0.0), (MAX_SPEED, MAX_PAUSE_SECONDS)] {
        room_with(platform((216.0, 300.0), speed, pause));
    }
    let mut room = room_with(platform((600.0, 300.0), 100.0, 1.0));
    room.terrain = vec![(200.0, 316.0, 500.0, 20.0), (664.0, 280.0, 20.0, 20.0)];
    room.validate_geometry().unwrap();
    // Beside a diagonal, not on it: a box around the whole path would hit this.
    let mut room = room_with(platform((600.0, 100.0), 100.0, 1.0));
    room.terrain = vec![(200.0, 100.0, 40.0, 40.0)];
    room.validate_geometry().unwrap();
    // Two platforms may cross.
    let mut room = room_with(platform((600.0, 300.0), 100.0, 1.0));
    room.movers.push(MovingPlatformPlacement {
        rect: (400.0, 200.0, 64.0, 16.0),
        to: (400.0, 400.0),
        speed: 100.0,
        pause_seconds: 0.0,
    });
    room.validate_geometry().unwrap();
}

#[test]
fn an_arrival_must_be_clear_of_the_whole_path() {
    let room = room_with(platform((600.0, 300.0), 100.0, 1.0));
    let error = room.validate_arrival((400.0, 300.0)).unwrap_err();
    assert!(error.contains("moving platform 0"), "{error}");
    room.validate_arrival((400.0, 276.0)).unwrap();
}

#[test]
fn a_toe_on_it_does_not_drag_a_player_off_a_ledge() {
    // A ledge flush with the platform's left end; the platform leaves to the right.
    let mut room = room_with(platform((500.0, 300.0), 120.0, 0.0));
    room.terrain = vec![(100.0, 300.0, 100.0, 20.0)];
    room.validate_geometry().unwrap();
    // One pixel of the player is over the platform, the rest over the ledge.
    let mut world = World::new(&room, (185.0, 276.0));
    world.idle(60);
    assert_eq!(world.at(), Vec2::new(185.0, 276.0));
    assert!(world.player.is_grounded());
    // With their middle over the platform they go with it, ledge under their back or not.
    let mut world = World::new(&room, (208.0, 276.0));
    world.idle(60);
    assert!(close(world.at().x, 268.0), "{:?}", world.at());
    assert!(world.riding());
}
