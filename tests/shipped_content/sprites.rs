//! The shipped sprite sheets: built files match their sources, and every body that names a
//! sheet has one.
use hollow_steps::boss_definition::BossDefinition;
use hollow_steps::charms::CharmCatalog;
use hollow_steps::definition_editor::DefinitionDraft;
use hollow_steps::item::Item;
use hollow_steps::player_body::PlayerBody;
use hollow_steps::sprite::{has_sheet, sheet_names, SheetMeta, SheetSource};
use macroquad::prelude::{Image, ImageFormat};

use super::assets;

const REBUILD: &str = "run `cargo run --example make_sprites`";

fn read(path: &std::path::Path) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

#[test]
fn shipped_sprite_sheets_match_their_sources() {
    let assets = assets();
    for name in sheet_names(&assets) {
        let file = format!("{name}.ron");
        let source = SheetSource::parse(&read(&assets.join("sprite_src").join(&file)))
            .unwrap_or_else(|error| panic!("{name}: {error}"));
        let (meta, atlas) = source.build();
        let built = assets.join("sprites").join(&file);
        let built_meta = SheetMeta::parse(&read(&built)).unwrap();
        assert!(built_meta == meta, "{name} is out of date: {REBUILD}");
        let png = std::fs::read(built.with_extension("png")).expect("the sheet's PNG");
        let image = Image::from_file_with_format(&png, Some(ImageFormat::Png)).unwrap();
        let size = (u32::from(image.width), u32::from(image.height));
        assert_eq!(size, (atlas.width, atlas.height), "{name}: {REBUILD}");
        assert!(
            image.bytes == atlas.rgba,
            "{name} is out of date: {REBUILD}"
        );
    }
}

#[test]
fn every_shipped_body_that_names_a_sprite_sheet_can_draw_it() {
    let assets = assets();
    let draft = DefinitionDraft::load(&assets).expect("shipped definitions must load");
    let mut bodies: Vec<_> = draft
        .entities
        .values()
        .filter_map(|entity| entity.body.clone())
        .collect();
    for entry in std::fs::read_dir(assets.join("bosses")).expect("the bosses folder") {
        let path = entry.expect("a directory entry").path();
        if path.extension().is_some_and(|x| x == "ron") {
            let boss = BossDefinition::from_ron(&read(&path)).expect("a valid boss");
            bodies.extend(boss.body);
        }
    }
    let player = PlayerBody::load(&assets).expect("the shipped player body");
    bodies.extend(player.map(|player| player.body().visual.clone()));
    for name in bodies.into_iter().filter_map(|body| body.sprite) {
        assert!(has_sheet(&assets, &name), "no sheet named {name}");
        let path = assets.join("sprites").join(format!("{name}.ron"));
        let meta = SheetMeta::parse(&read(&path)).unwrap();
        assert!(meta.animations.contains_key("idle"), "{name} has no idle");
    }
}

#[test]
fn every_item_and_shipped_charm_has_its_own_picture() {
    let assets = assets();
    let meta = |name: &str| {
        let path = assets.join("sprites").join(format!("{name}.ron"));
        SheetMeta::parse(&read(&path)).unwrap()
    };
    let items = meta("items");
    for item in Item::ALL {
        let name = match item {
            Item::AmberShard => "shard".to_owned(),
            Item::Dash => "dash".to_owned(),
            Item::DoubleJump => "double_jump".to_owned(),
            Item::WallJump => "wall_jump".to_owned(),
            Item::Key(id) => format!("key{id}"),
        };
        assert!(items.animations.contains_key(&name), "no picture {name}");
    }
    let charms = meta("charms");
    let catalog = CharmCatalog::load(&assets, f32::MAX).expect("the shipped charms");
    for charm in catalog.charms() {
        let id = &charm.id;
        assert!(charms.animations.contains_key(id), "no picture for {id}");
    }
    for name in ["coin", "glint", "burst"] {
        assert!(meta(name).animations.contains_key("idle"), "{name}");
    }
}

#[test]
fn every_prop_that_is_drawn_from_a_sheet_has_its_animations() {
    let assets = assets();
    let ways = ["up", "down", "left", "right"];
    let tinted = ["up_tint", "down_tint", "left_tint", "right_tint"];
    let hazard: Vec<&str> = ways.into_iter().chain(tinted).collect();
    let needed: [(&str, &[&str]); 11] = [
        ("shop", &["idle"]),
        ("switch", &["off", "on", "off_tint", "on_tint"]),
        ("wall", &["idle"]),
        ("crack", &["idle"]),
        ("crumble", &["idle"]),
        ("mover", &["idle", "end"]),
        ("barrier", &["idle", "tint"]),
        ("grate", &["idle"]),
        ("spikes", &hazard),
        ("thorns", &hazard),
        ("lava", &hazard),
    ];
    for (sheet, names) in needed {
        let path = assets.join("sprites").join(format!("{sheet}.ron"));
        let meta = SheetMeta::parse(&read(&path)).unwrap();
        for name in names {
            assert!(meta.animations.contains_key(*name), "{sheet}: no {name}");
        }
    }
}
