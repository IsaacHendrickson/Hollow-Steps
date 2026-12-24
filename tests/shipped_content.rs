//! The only test file that reads the real `assets/` folder. It loads and validates what ships,
//! one test per area, and asserts nothing about its content: no numbers, names, layouts or
//! coordinates, because the owner changes those in the editor. Anything that checks what an
//! enemy, room or body does lives on fixtures (`tests/fixtures/`, `tests/support/`).
use std::path::{Path, PathBuf};

use hollow_steps::game::GameState;

#[path = "shipped_content/gates_at_max_buffs.rs"]
mod gates_at_max_buffs;
#[path = "shipped_content/pieces_barrier_yard.rs"]
mod pieces_barrier_yard;
#[path = "shipped_content/pieces_brute_hall.rs"]
mod pieces_brute_hall;
#[path = "shipped_content/pieces_charm_slots.rs"]
mod pieces_charm_slots;
#[path = "shipped_content/pieces_cinder_den.rs"]
mod pieces_cinder_den;
#[path = "shipped_content/pieces_corridors.rs"]
mod pieces_corridors;
#[path = "shipped_content/pieces_gates.rs"]
mod pieces_gates;
#[path = "shipped_content/pieces_low_roof.rs"]
mod pieces_low_roof;
#[path = "shipped_content/pieces_quiet_alcove.rs"]
mod pieces_quiet_alcove;
#[path = "shipped_content/pieces_side_rooms.rs"]
mod pieces_side_rooms;
#[path = "shipped_content/pieces_spike_cellar.rs"]
mod pieces_spike_cellar;
#[path = "shipped_content/pieces_spitter_run.rs"]
mod pieces_spitter_run;
#[path = "shipped_content/pieces_start_pool.rs"]
mod pieces_start_pool;
#[path = "shipped_content/pieces_swoop_gallery.rs"]
mod pieces_swoop_gallery;
#[path = "shipped_content/pieces_watched_ledge.rs"]
mod pieces_watched_ledge;
#[path = "shipped_content/sprites.rs"]
mod sprites;
mod support;

fn assets() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("assets")
}

#[test]
fn shipped_rooms_load_and_validate() {
    // Startup validates room geometry, entities, behaviors, charms, and exit destinations,
    // including saved custom rooms.
    GameState::try_new(&assets()).expect("shipped rooms must load and validate");
}

#[test]
fn shipped_behavior_presets_load_and_validate() {
    hollow_steps::preset::load_presets(&assets().join("presets"))
        .expect("shipped behavior presets must load and validate");
}

#[test]
fn shipped_player_body_loads_and_validates() {
    // The wanderer template, its four poses and the look must load and fit together.
    hollow_steps::player_body::PlayerBody::load(&assets())
        .expect("shipped player body must load and validate")
        .expect("the shipped assets include a player body");
}

#[test]
fn shipped_boss_body_loads_and_validates() {
    // Every boss definition, with its body template, hurt pose and colors, must load and fit
    // together.
    hollow_steps::boss_definition::BossDefinitions::load(&assets())
        .expect("shipped bosses must load and validate");
}

#[test]
fn every_shipped_boss_file_passes_from_ron_and_spawns() {
    // Each file in assets/bosses goes through `BossDefinition::from_ron` (the validation every
    // definition has to pass) and the catalog can spawn the boss it names. No names, numbers or
    // attacks are asserted: the owner edits those in the editor.
    let assets = assets();
    let catalog = hollow_steps::boss_definition::BossDefinitions::load(&assets)
        .expect("shipped bosses must load and validate");
    let mut files = 0;
    for entry in std::fs::read_dir(assets.join("bosses")).expect("the bosses folder") {
        let path = entry.expect("a directory entry").path();
        if path.extension().and_then(|extension| extension.to_str()) != Some("ron") {
            continue;
        }
        let source = std::fs::read_to_string(&path).expect("a readable boss file");
        let definition = hollow_steps::boss_definition::BossDefinition::from_ron(&source)
            .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
        catalog
            .spawn(&definition.name, macroquad::math::Vec2::new(480.0, 300.0))
            .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
        files += 1;
    }
    assert!(files >= 1, "the shipped assets hold at least one boss");
}

#[test]
fn shipped_body_templates_and_poses_load_and_fit_the_enemies() {
    let assets = assets();
    // Loading validates every template and every pose; loading the enemies checks each one's
    // body, flap poses and behavior against them.
    hollow_steps::body::load_body_templates(&assets.join("bodies"))
        .expect("shipped body templates must load and validate");
    hollow_steps::pose::load_poses(&assets.join("poses"))
        .expect("shipped poses must load and validate");
    hollow_steps::enemy::EnemyDefinitions::load(&assets)
        .expect("shipped enemies must load and validate");
}

#[test]
fn shipped_charms_load_and_validate() {
    let assets = assets();
    // The cost of every charm has to fit the shipped max mana.
    let vitals = hollow_steps::vitals::VitalsConfig::load(&assets)
        .expect("shipped vitals must load and validate");
    let charms = hollow_steps::charms::CharmCatalog::load(&assets, vitals.max_mana)
        .expect("shipped charms must load and validate");
    // The max mana guard: no charm costs more than the base max mana, so each one fits alone.
    for charm in charms.charms() {
        assert!(
            charm.mana_cost <= vitals.max_mana,
            "{} costs too much",
            charm.id
        );
        let mut state = hollow_steps::charms::CharmState::default();
        state.grant(&charm.id);
        state
            .can_equip(&charms, &charm.id, vitals.max_mana)
            .unwrap_or_else(|error| panic!("{} cannot be worn alone: {error}", charm.id));
    }
    // Every charm has a swatch of its own (the inventory and the rooms tell them apart by it).
    let mut colors: Vec<_> = charms.charms().iter().map(|charm| charm.color).collect();
    let total = colors.len();
    colors.sort_unstable();
    colors.dedup();
    assert_eq!(colors.len(), total, "two charms share a color");
}

#[test]
fn shipped_upgrades_load_and_validate() {
    // Load only: which upgrades there are and what they cost is the owner's to change.
    hollow_steps::upgrades::UpgradeCatalog::load(&assets())
        .expect("shipped upgrades.ron must load and validate");
}

#[test]
fn shipped_terrain_presets_and_room_palettes_load_and_validate() {
    let assets = assets();
    hollow_steps::terrain_styles::TerrainStyles::load(&assets)
        .expect("shipped terrain presets must load and validate");
    // Every room has to name a preset the game knows (and may override colors) for the game to
    // start.
    let game = GameState::try_new(&assets).expect("shipped rooms must load and validate");
    game.room().terrain_style.validate().unwrap();
    let rooms = hollow_steps::room::load_rooms(&assets).expect("shipped rooms load");
    for room in &rooms {
        game.terrain_styles()
            .resolve(&room.terrain_style)
            .unwrap_or_else(|error| panic!("{:?}: {error}", room.id));
    }
}

#[test]
fn shipped_run_rules_and_hub_room_load_and_validate() {
    let assets = assets();
    let config = hollow_steps::run::RunConfig::load(&assets).expect("shipped run.ron must load");
    // Startup loads every room and checks the run rules against them: the hub, the start room and
    // the final boss room must all exist.
    let game = GameState::try_new(&assets).expect("shipped rooms and run rules must fit together");
    if let Some(hub) = config.hub_room {
        assert_eq!(game.room().id, hub, "the game starts in the hub");
    }
}

#[test]
fn shipped_difficulty_loads_and_validates() {
    let assets = assets();
    assert!(
        assets.join(hollow_steps::difficulty::FILE_NAME).is_file(),
        "assets/difficulty.ron ships with the game"
    );
    hollow_steps::difficulty::Difficulty::load(&assets).expect("shipped difficulty.ron must load");
}

#[test]
fn shipped_variety_loads_and_validates() {
    // Only that the file ships and passes the same checks as at start-up; it asserts no numbers.
    let assets = assets();
    assert!(
        assets
            .join(hollow_steps::variety::flip::FILE_NAME)
            .is_file(),
        "assets/variety.ron ships with the game"
    );
    hollow_steps::variety::VarietyRules::load(&assets).expect("shipped variety.ron must load");
}

#[test]
fn shipped_variety_has_a_valid_generator_section() {
    // The section ships with the file and passes the same checks as at start-up; what it says
    // (whether it is on, how many rooms) is the owner's to edit, so no value is asserted.
    let assets = assets();
    let text = std::fs::read_to_string(assets.join(hollow_steps::variety::flip::FILE_NAME))
        .expect("assets/variety.ron ships with the game");
    assert!(
        text.contains("generator:"),
        "assets/variety.ron has a generator section"
    );
    let rules = hollow_steps::variety::VarietyRules::load(&assets).expect("shipped variety.ron");
    rules
        .generator
        .validate()
        .expect("the shipped generator section must be valid");
}

#[test]
fn shipped_dungeon_has_no_problems() {
    // Opens the editor on the shipped rooms (custom rooms included) and runs Check dungeon, the
    // same check as its button, under the shipped run rules. It asserts nothing about content.
    let mut game = GameState::try_new(&assets()).expect("shipped rooms must load");
    game.toggle_editor().expect("the editor must open");
    let problems = game.editor().expect("editor is open").check_dungeon();
    let text: Vec<_> = problems.iter().map(|problem| problem.text()).collect();
    assert!(
        problems.is_empty(),
        "Check dungeon found:\n{}",
        text.join("\n")
    );
}

#[test]
fn shipped_variety_rules_load_and_any_shipped_pieces_generate_clean_dungeons() {
    // The shipped variety rules load, and the shipped pool builds: seeds 0 to 99 each give a plan
    // whose Check dungeon is empty, whatever `generator.enabled` says (`generate` ignores that
    // switch, so CI proves the pool builds even with the generator off). The sweep has to mean
    // something, so the pool must hold a Start piece, a Boss piece and at least `rooms.min`
    // pieces. It asserts nothing about content: no names, ids, numbers or layouts.
    use hollow_steps::piece::PieceRole;
    let assets = assets();
    let rules = hollow_steps::variety::VarietyRules::load(&assets)
        .expect("shipped variety.ron must load")
        .generator;
    let mut game = GameState::try_new(&assets).expect("shipped rooms must load");
    game.toggle_editor().expect("the editor must open");
    let inputs = game.editor().expect("editor is open").preview_inputs();
    let with_role = |role| {
        inputs
            .pieces
            .iter()
            .filter(|(_, layout)| layout.piece.is_some_and(|piece| piece.role == role))
            .count()
    };
    assert!(
        with_role(PieceRole::Start) > 0,
        "the shipped pool has a Start piece"
    );
    assert!(
        with_role(PieceRole::Boss) > 0,
        "the shipped pool has a Boss piece"
    );
    let pieces = inputs
        .pieces
        .iter()
        .filter(|(_, layout)| layout.piece.is_some())
        .count();
    let (rooms_min, _) = rules.rooms.bounds();
    assert!(
        pieces >= rooms_min,
        "the shipped pool has {pieces} pieces, fewer than generator.rooms.min ({rooms_min})"
    );
    let hub = inputs.hub.as_ref().expect("the hub room must exist");
    for seed in 0..100 {
        let plan =
            hollow_steps::dungeon_gen::generate(&inputs.pieces, hub, &inputs.config, &rules, seed)
                .unwrap_or_else(|error| panic!("seed {seed}: {error}"));
        let problems = hollow_steps::dungeon_check::check(&plan.catalog(), &inputs.config);
        let text: Vec<_> = problems.iter().map(|problem| problem.text()).collect();
        assert!(
            problems.is_empty(),
            "seed {seed}: Check dungeon found:\n{}",
            text.join("\n")
        );
    }
}

#[test]
fn shipped_pieces_and_rules_lay_the_charms_a_run_can_find_in_every_generated_dungeon() {
    // The same sweep with the charms a run hands out: those of charms.ron the player does not
    // start with. Each of seeds 0 to 99 gives a plan that Check dungeon passes, with as many
    // charms laid as generator.charms asks for (cut to the charms there are), each a different
    // one. It asserts no names, ids, numbers or layouts: only what the rules and files say.
    let assets = assets();
    let rules = hollow_steps::variety::VarietyRules::load(&assets)
        .expect("shipped variety.ron must load")
        .generator;
    let vitals = hollow_steps::vitals::VitalsConfig::load(&assets).expect("shipped vitals load");
    let catalog = hollow_steps::charms::CharmCatalog::load(&assets, vitals.max_mana)
        .expect("shipped charms load");
    let mut ids: Vec<String> = catalog
        .charms()
        .iter()
        .filter(|charm| !charm.owned_at_start)
        .map(|charm| charm.id.clone())
        .collect();
    ids.sort();
    let mut game = GameState::try_new(&assets).expect("shipped rooms must load");
    game.toggle_editor().expect("the editor must open");
    let inputs = game.editor().expect("editor is open").preview_inputs();
    let hub = inputs.hub.as_ref().expect("the hub room must exist");
    let (min, max) = rules.charms.bounds();
    let (min, max) = (min.min(ids.len()), max.min(ids.len()));
    let mut most = 0;
    for seed in 0..100 {
        let plan = hollow_steps::dungeon_gen::generate_with_charms(
            &inputs.pieces,
            hub,
            &inputs.config,
            &rules,
            &ids,
            seed,
        )
        .unwrap_or_else(|error| panic!("seed {seed}: {error}"));
        let problems = hollow_steps::dungeon_check::check(&plan.catalog(), &inputs.config);
        let text: Vec<_> = problems.iter().map(|problem| problem.text()).collect();
        assert!(
            problems.is_empty(),
            "seed {seed}: Check dungeon found:\n{}",
            text.join("\n")
        );
        // The charms a piece holds of its own do not count: only the ones the generator laid.
        let mut laid = Vec::new();
        for room in &plan.rooms {
            let own = inputs
                .pieces
                .iter()
                .find(|(id, _)| *id == room.piece)
                .map_or(0, |(_, layout)| layout.charms.len());
            laid.extend(room.layout.charms.iter().skip(own).map(|c| c.charm.clone()));
        }
        assert!(
            (min..=max).contains(&laid.len()),
            "seed {seed}: {} charms laid, {min} to {max} asked for",
            laid.len()
        );
        let mut distinct = laid.clone();
        distinct.sort();
        distinct.dedup();
        assert_eq!(distinct.len(), laid.len(), "seed {seed}: a charm twice");
        assert!(laid.iter().all(|id| ids.contains(id)), "seed {seed}");
        most = most.max(laid.len());
    }
    assert!(
        max == 0 || most > 0,
        "{max} charms asked for and no seed laid one"
    );
}

#[test]
fn a_shipped_piece_that_is_not_the_boss_piece_holds_a_boss_only_from_tier_1() {
    // Structure only: a boss in a piece other than a Boss piece is a mini-boss. It locks the
    // room's exits while it lives, so it must be out of play at tier 0, where a run starts
    // (`min_tier` 1 or more). No names, ids or layouts, and the sweep must have something to
    // check: the pool holds at least one such piece.
    use hollow_steps::piece::PieceRole;
    let rooms = assets().join("rooms");
    let mut mini_bosses = 0;
    for entry in std::fs::read_dir(&rooms).expect("assets/rooms must be readable") {
        let path = entry.expect("a directory entry").path();
        if path.extension().is_none_or(|extension| extension != "ron") {
            continue;
        }
        let document = hollow_steps::editor_files::read_document(&path)
            .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
        let Some(piece) = document.layout.as_ref().and_then(|layout| layout.piece) else {
            continue;
        };
        let Some(boss) = document.boss else { continue };
        if piece.role == PieceRole::Boss {
            continue;
        }
        mini_bosses += 1;
        assert!(
            boss.min_tier >= 1,
            "{}: a boss in a {:?} piece has min_tier {}, it must be 1 or more",
            path.display(),
            piece.role,
            boss.min_tier
        );
    }
    assert!(mini_bosses > 0, "the pool holds a piece with a mini-boss");
}

#[test]
fn shipped_files_make_auto_generate_a_run_and_never_play_the_fixed_dungeon() {
    // A run in the shipped game is generated: with the shipped variety.ron and the shipped pieces,
    // F4's Auto says generate, and Never says the fixed dungeon whatever the file says. It asserts
    // no numbers, names or layouts, only the two answers.
    use hollow_steps::piece::PieceRole;
    use hollow_steps::variety::{decide_generation, GenerateChoice};
    let assets = assets();
    let rules = hollow_steps::variety::VarietyRules::load(&assets)
        .expect("shipped variety.ron must load")
        .generator;
    let mut game = GameState::try_new(&assets).expect("shipped rooms must load");
    game.toggle_editor().expect("the editor must open");
    let inputs = game.editor().expect("editor is open").preview_inputs();
    let has = |role| {
        inputs
            .pieces
            .iter()
            .any(|(_, layout)| layout.piece.is_some_and(|piece| piece.role == role))
    };
    let has_ends = has(PieceRole::Start) && has(PieceRole::Boss);
    assert!(
        decide_generation(GenerateChoice::Auto, &rules, has_ends),
        "with the shipped files, Auto generates a run"
    );
    assert!(
        !decide_generation(GenerateChoice::Never, &rules, has_ends),
        "Never plays the fixed dungeon whatever the shipped files say"
    );
}

#[test]
fn shipped_rooms_render_in_the_room_preview() {
    // Every shipped room loads the way the game loads it and prints as text at the default cell,
    // whose size is chosen from the widest of them. It asserts nothing about what a room holds.
    use hollow_steps::room_preview::{self, load, Ruler};
    let assets = assets();
    let rooms = load::load_all(&assets).expect("shipped rooms must load");
    assert!(!rooms.is_empty(), "the shipped rooms are listed");
    let ruler = Ruler::shipped(&assets).expect("the shipped tuning must give a ruler");
    let cell = room_preview::default_cell(load::widest(&rooms));
    for loaded in &rooms {
        let scene = loaded.scene();
        let label = room_preview::room_label(loaded.id);
        let cell =
            room_preview::check_cell(&scene, cell).unwrap_or_else(|e| panic!("{label}: {e}"));
        assert!(
            room_preview::columns(loaded.room.bounds.w, cell) <= room_preview::DEFAULT_MAX_COLUMNS,
            "{label} is within 200 characters at the default cell"
        );
        let text = room_preview::render(&scene, &ruler, cell);
        assert!(
            text.starts_with(&format!("Room {label}")),
            "{label}: {text}"
        );
        assert!(
            text.contains("Placed things") && text.contains("Legend"),
            "{label}"
        );
        // Loading one room by its id gives the same picture as loading them all.
        let again = load::load_one(&assets, loaded.id).unwrap_or_else(|e| panic!("{label}: {e}"));
        assert_eq!(
            room_preview::render(&again.scene(), &ruler, cell),
            text,
            "{label}"
        );
    }
    let config = hollow_steps::run::RunConfig::load(&assets).expect("shipped run.ron must load");
    if let Some(hub) = config.hub_room {
        assert_eq!(load::parse_id(&assets, "hub"), Ok(hub));
    }
}

#[test]
fn every_sound_the_shipped_audio_mapping_names_has_a_file() {
    let config = hollow_steps::sound::SoundConfig::load(&assets())
        .expect("shipped audio mapping must load and validate");
    let dir = assets().join(hollow_steps::sound::SOUND_DIR);
    for name in config.sound_names() {
        let file = dir.join(format!("{name}.wav"));
        assert!(file.is_file(), "no {name}.wav ships for the audio mapping");
    }
}

#[test]
fn shipped_tile_sets_load_with_every_tile_for_every_preset() {
    let styles = hollow_steps::terrain_styles::TerrainStyles::load(&assets()).unwrap();
    for preset in styles.names() {
        let file = assets()
            .join(hollow_steps::terrain_tiles::FOLDER)
            .join(format!("{preset}.ron"));
        let text = std::fs::read_to_string(&file).expect("a tile set per preset");
        let set = hollow_steps::sprite::SheetSource::parse(&text)
            .unwrap_or_else(|error| panic!("{}: {error}", file.display()));
        for tile in hollow_steps::terrain_tiles::REQUIRED {
            assert!(set.animations.contains_key(tile), "{preset}: no {tile}");
        }
    }
}

#[test]
fn shipped_backgrounds_have_every_picture_they_name() {
    let look = hollow_steps::scene_look::SceneLook::load(&assets()).unwrap();
    for layer in look.all_layers() {
        let file = assets()
            .join("backdrops")
            .join(format!("{}.png", layer.image));
        assert!(file.is_file(), "{}", file.display());
    }
    for prop in hollow_steps::background::Prop::ALL {
        let file = assets().join("props").join(format!("{}.png", prop.file()));
        assert!(file.is_file(), "{}", file.display());
    }
}
