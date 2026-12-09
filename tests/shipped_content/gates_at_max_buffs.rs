//! Every gate of the shipped dungeon pieces, checked at maximum move speed: with every move speed
//! charm and upgrade at its maximum, does the jump with no ability still fail where the gate says
//! an ability is needed? It runs `tests/support/path/gate.rs` on each gate that a piece marks (the
//! pieces with a path script in `pieces_gates.rs` today, and any piece with a gate added later), so
//! it asserts no numbers, names or layouts: only that no marked crossing is open to the buffed
//! player. A gate the family of scripts cannot solve at all is "not covered": it is printed, not a
//! failure (`cargo test gates_at_max_buffs -- --nocapture` shows the table).
use std::path::Path;

use hollow_steps::editor::RoomLayout;
use hollow_steps::editor_files::read_document;
use hollow_steps::exit_arrival::arrival_next_to;
use hollow_steps::gates::{Entrance, ExitRef};
use hollow_steps::player::PlayerConfig;
use hollow_steps::room::RoomId;

use crate::support::path::*;

/// The player with every move speed buff at its maximum, from the shipped player numbers, charms
/// and upgrades: the same helper `src/reach.rs` builds its no-ability scenario with.
fn shipped_buffed() -> PlayerConfig {
    use hollow_steps::charms::CharmCatalog;
    use hollow_steps::tuning::TuningConfig;
    use hollow_steps::upgrades::{max_totals, UpgradeCatalog};
    use hollow_steps::vitals::VitalsConfig;
    let assets = crate::assets();
    let tuning = TuningConfig::load(&assets).expect("the shipped player numbers");
    let vitals = VitalsConfig::load(&assets).expect("the shipped vitals");
    let charms = CharmCatalog::load(&assets, vitals.max_mana).expect("the shipped charms");
    let upgrades = UpgradeCatalog::load(&assets).expect("the shipped upgrades");
    hollow_steps::reach::buffed_player(&tuning, &vitals, charms.charms(), &max_totals(&upgrades))
}

/// One gate of a shipped piece, ready to check.
struct Crossing {
    /// The piece's file number: `room_<number>.ron`.
    piece: u32,
    room: RoomLayout,
    arrival: Option<Arrival>,
    exit: usize,
    lack: hollow_steps::ability::Ability,
    entrance: String,
}

/// Every room file of the assets that is a dungeon piece, by file number.
fn pieces() -> Vec<(u32, RoomLayout)> {
    let dir = crate::assets().join("rooms");
    let mut found: Vec<(u32, RoomLayout)> = std::fs::read_dir(&dir)
        .unwrap_or_else(|e| panic!("{}: {e}", dir.display()))
        .filter_map(|entry| {
            let path = entry.ok()?.path();
            let number = path_number(&path)?;
            let layout = read_document(&path).ok()?.layout?;
            layout.piece.is_some().then_some((number, layout))
        })
        .collect();
    found.sort_by_key(|(number, _)| *number);
    found
}

/// `room_<number>.ron` gives the number.
fn path_number(path: &Path) -> Option<u32> {
    let stem = path.file_stem()?.to_str()?;
    stem.strip_prefix("room_")?.parse().ok()
}

/// Where the player stands when it comes in through the entrance a gate names: the spawn, or the
/// arrival next to the exit of this room that leads to the room the entrance comes from.
fn arrival_of(room: &RoomLayout, from: &Entrance, exit: usize) -> Option<Arrival> {
    match from {
        Entrance::Spawn => Some(Arrival::Spawn),
        Entrance::Arrival { room: source, .. } => {
            let port = room
                .exits
                .iter()
                .enumerate()
                .position(|(index, e)| index != exit && e.target_room == *source)?;
            Some(Arrival::At(arrival_next_to(room, port).ok()?))
        }
    }
}

fn entrance_text(from: &Entrance) -> String {
    match from {
        Entrance::Spawn => "the spawn".to_owned(),
        Entrance::Arrival { room, .. } => match room {
            RoomId::Custom(number) => format!("an arrival from room_{number}"),
            other => format!("an arrival from {other:?}"),
        },
    }
}

fn crossings() -> Vec<Crossing> {
    let mut all = Vec::new();
    for (piece, room) in pieces() {
        for gate in &room.gates {
            let Some(exit) = room.exits.iter().position(|e| ExitRef::of(e) == gate.exit) else {
                continue; // a gate that names no exit is reported by Check dungeon
            };
            let Some(&lack) = gate.needs.first() else {
                continue;
            };
            all.push(Crossing {
                piece,
                arrival: arrival_of(&room, &gate.from, exit),
                entrance: entrance_text(&gate.from),
                room: room.clone(),
                exit,
                lack,
            });
        }
    }
    all
}

#[test]
fn every_gate_of_the_shipped_pieces_holds_at_maximum_move_speed() {
    let buffed = shipped_buffed();
    let crossings = crossings();
    assert!(
        !crossings.is_empty(),
        "the shipped pieces mark at least one gate, so the sweep has something to check"
    );
    let (mut open, mut table) = (Vec::new(), Vec::new());
    for c in &crossings {
        let name = format!(
            "room_{} {} -> exit {} lacking {}",
            c.piece,
            c.entrance,
            c.exit,
            c.lack.name()
        );
        let Some(arrival) = c.arrival else {
            table.push(format!(
                "{name}: not covered (no exit of the piece leads to the entrance)"
            ));
            continue;
        };
        let check =
            check_gate_holds_at_max_buffs(&c.room, arrival, Target::Exit(c.exit), c.lack, &buffed);
        // The control: holding everything at maximum buffs the family does solve the crossing, so
        // finding no way without the ability means something.
        let target = Target::Exit(c.exit);
        let control = sweep(&c.room, arrival, target, &everything_held(&c.room), &buffed);
        let text = format!(
            "{name}: {} in {:.1} s\n    {}\n    control, everything held at maximum buffs: {}",
            check.label(),
            check.elapsed().as_secs_f32(),
            check.report(c.lack.into()),
            control
                .found
                .as_ref()
                .map_or("no way found".to_owned(), |f| f.member.text())
        );
        if let GateCheck::NotHeld { .. } = check {
            open.push(text.clone());
        }
        table.push(text);
    }
    println!("{}", table.join("\n"));
    assert!(
        open.is_empty(),
        "a shipped gate is open to the buffed player without its ability:\n{}",
        open.join("\n")
    );
}
