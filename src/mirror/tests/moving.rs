//! Moving platforms in a mirror: both ends of the path flip, the numbers stay.
use super::rich::rich;
use crate::mirror::mirror_layout;
use crate::moving::MovingPlatformPlacement;

#[test]
fn a_moving_platform_and_its_path_are_mirrored() {
    let mut room = rich();
    // The rich room's bounds are (100, 50, 800, 400): a point x mirrors to 1000 - x.
    room.movers = vec![MovingPlatformPlacement {
        rect: (500.0, 120.0, 48.0, 16.0),
        to: (600.0, 90.0),
        speed: 90.0,
        pause_seconds: 1.0,
    }];
    room.validate_geometry().unwrap();

    let mirrored = mirror_layout(&room);

    mirrored.validate_geometry().unwrap();
    assert_eq!(mirrored.movers[0].rect, (452.0, 120.0, 48.0, 16.0));
    assert_eq!(mirrored.movers[0].to, (352.0, 90.0));
    assert_eq!(mirrored.movers[0].speed, 90.0);
    assert_eq!(mirrored.movers[0].pause_seconds, 1.0);
    assert_eq!(mirror_layout(&mirrored), room);
}
