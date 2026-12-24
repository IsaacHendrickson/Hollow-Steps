use super::*;

fn inputs(solids: &[Rect]) -> RoomInputs<'_> {
    RoomInputs {
        room: RoomId::First,
        bounds: Rect::new(0.0, 0.0, 960.0, 460.0),
        floor_y: 420.0,
        exits: &[],
        solids,
    }
}

fn bare() -> Look {
    Look {
        draw_boundary: false,
        ..Look::default()
    }
}

fn inside(piece: Rect, solid: Rect) -> bool {
    piece.x >= solid.x - 0.01
        && piece.y >= solid.y - 0.01
        && piece.right() <= solid.right() + 0.01
        && piece.bottom() <= solid.bottom() + 0.01
}

fn is_decor(quad: &TileQuad) -> bool {
    quad.tile.starts_with("plant") || quad.tile.starts_with("hang")
}

#[test]
fn plants_and_hanging_rock_stay_thin_and_out_of_other_solids() {
    let solids = [
        Rect::new(0.0, 200.0, 640.0, 40.0),
        Rect::new(200.0, 160.0, 100.0, 40.0),
    ];
    let (quads, _) = build(&inputs(&solids), &bare());
    let decor: Vec<_> = quads.iter().filter(|q| is_decor(q)).collect();
    assert!(!decor.is_empty());
    for quad in decor {
        assert!(quad.to.h <= 6.0, "{quad:?}");
        assert!(!solids.iter().any(|s| covers(s, &quad.to)), "{quad:?}");
    }
    let mut look = bare();
    look.palette.moss = false;
    let (quads, _) = build(&inputs(&solids), &look);
    assert!(!quads.iter().any(|q| q.tile.starts_with("plant")));
}

#[test]
fn every_piece_is_clipped_to_its_solid_and_reads_inside_its_tile() {
    for solid in [
        Rect::new(100.0, 100.0, 144.0, 20.0),
        Rect::new(7.0, 9.0, 10.0, 6.0),
        Rect::new(300.0, 200.0, 33.0, 97.0),
    ] {
        let solids = [solid];
        let (quads, boundary) = build(&inputs(&solids), &bare());
        assert!(!boundary && !quads.is_empty());
        for quad in quads.into_iter().filter(|q| !is_decor(q)) {
            assert!(inside(quad.to, solid), "{quad:?} leaves {solid:?}");
            assert!(quad.from.0 >= 0.0 && quad.from.1 >= 0.0, "{quad:?}");
            assert!(quad.from.0 + quad.to.w / ART_PIXEL <= TILE_ART + 0.01);
            assert!(quad.from.1 + quad.to.h / ART_PIXEL <= TILE_ART + 0.01);
            assert!(REQUIRED.contains(&quad.tile), "{}", quad.tile);
        }
    }
}

#[test]
fn a_thin_platform_has_a_top_an_underside_sides_and_corners() {
    let solids = [Rect::new(100.0, 100.0, 144.0, 20.0)];
    let (quads, _) = build(&inputs(&solids), &bare());
    for name in [
        "left",
        "right",
        "top_left",
        "top_right",
        "bottom_left",
        "bottom_right",
    ] {
        assert!(quads.iter().any(|q| q.tile == name), "no {name}");
    }
    assert!(quads.iter().any(|q| q.tile.starts_with("top")));
    assert!(quads.iter().any(|q| q.tile.starts_with("under")));
}

#[test]
fn the_same_room_always_gets_the_same_tiles_and_a_new_seed_reshuffles() {
    let solids = [Rect::new(0.0, 100.0, 640.0, 200.0)];
    let first = build(&inputs(&solids), &bare());
    assert_eq!(first, build(&inputs(&solids), &bare()));
    let mut look = bare();
    look.palette.seed_offset = 9;
    assert_ne!(first.0, build(&inputs(&solids), &look).0);
}

#[test]
fn broken_and_empty_solids_get_nothing() {
    for solid in [
        Rect::new(0.0, 0.0, 0.0, 20.0),
        Rect::new(0.0, 0.0, 20.0, -1.0),
        Rect::new(f32::NAN, 0.0, 20.0, 20.0),
    ] {
        let solids = [solid];
        assert!(build(&inputs(&solids), &bare()).0.is_empty());
    }
}

#[test]
fn only_the_colors_a_room_changes_are_recolored() {
    let set = SheetSource::parse(
        r#"(size: (1, 1), anchor: (0, 0),
            palette: {'f': "010101", 's': "020202", 'h': "030303", 'm': "040404",
                      'l': "050505", 'e': "060606", 'a': "070707", 't': "080808"},
            animations: {"fill0": (ms: [1], loops: false, frames: ["f"])})"#,
    )
    .unwrap();
    let base = TerrainStyle::default();
    assert_eq!(recolor(&set, &base, &base).palette, set.palette);
    let wanted = TerrainStyle {
        fill: (1.0, 0.0, 0.0),
        ..base
    };
    let out = recolor(&set, &base, &wanted);
    assert_eq!(out.palette[&'f'], "ff0000");
    assert_eq!(out.palette[&'e'], set.palette[&'e']);
    assert_eq!(out.palette[&'a'], set.palette[&'a']);
}

#[test]
fn plants_keep_a_tile_away_from_hazards() {
    let solids = [Rect::new(0.0, 200.0, 640.0, 40.0)];
    let mut tiles = TileLook::default();
    let has_decor = |quads: &[TileQuad]| quads.iter().any(is_decor);
    let (open, _) = tiles.room_tiles(&inputs(&solids), &[], &bare());
    assert!(has_decor(open));
    let spikes = [Rect::new(0.0, 190.0, 640.0, 60.0)];
    let (covered, _) = tiles.room_tiles(&inputs(&solids), &spikes, &bare());
    assert!(!has_decor(covered));
}
