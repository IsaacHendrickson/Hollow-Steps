//! Crumbling platforms in a mirror: the rectangle flips, the times stay.
use super::rich::rich;
use crate::crumble::CrumblePlacement;
use crate::mirror::mirror_layout;

#[test]
fn a_crumbling_platform_is_mirrored_and_keeps_its_times() {
    let mut room = rich();
    // The rich room's bounds are (100, 50, 800, 400): a point x mirrors to 1000 - x.
    room.crumbles = vec![CrumblePlacement {
        rect: (500.0, 200.0, 48.0, 16.0),
        delay_seconds: 0.7,
        respawn_seconds: 4.0,
    }];
    room.validate_geometry().unwrap();

    let mirrored = mirror_layout(&room);

    mirrored.validate_geometry().unwrap();
    assert_eq!(mirrored.crumbles[0].rect, (452.0, 200.0, 48.0, 16.0));
    assert_eq!(mirrored.crumbles[0].delay_seconds, 0.7);
    assert_eq!(mirrored.crumbles[0].respawn_seconds, 4.0);
    assert_eq!(mirror_layout(&mirrored), room);
}
