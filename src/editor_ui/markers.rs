//! The markers the editor draws and hit-tests on the canvas: enemies, the boss, items, charms, pickup slots,
//! hazards, exits,
//! the room spawn, the selected enemy's patrol handles, the arrival points of other rooms' exits
//! that lead here, or the arrival point of one exit.
use hollow_steps::editor::{EditorSession, Selection};
use hollow_steps::item::ITEM_SIZE;
use hollow_steps::room_charms::CHARM_SIZE;
use macroquad::prelude::*;

/// The hazard marker's color (magenta, apart from the red enemies).
const HAZARD: Color = Color::new(0.95, 0.2, 0.75, 1.0);
/// The pickup slot ring's color (teal, apart from the gold items).
const SLOT: Color = Color::new(0.2, 0.85, 0.8, 1.0);

pub(crate) fn editor_markers(
    editor: &EditorSession,
    destination: Option<usize>,
    selected: Option<Selection>,
) -> Vec<(Selection, Rect, Color)> {
    let body =
        |p: Vec2, size: Vec2| Rect::new(p.x - size.x / 2.0, p.y - size.y / 2.0, size.x, size.y);
    if let Some(i) = destination {
        return editor
            .draft
            .layout
            .exits
            .get(i)
            .map(|exit| {
                vec![(
                    Selection::Destination(i),
                    body(exit.spawn.into(), vec2(32.0, 48.0)),
                    PURPLE,
                )]
            })
            .unwrap_or_default();
    }
    let mut markers = Vec::new();
    for (i, enemy) in editor.draft.enemies.iter().enumerate() {
        if let Ok(size) = editor.definitions.size(&enemy.definition) {
            markers.push((
                Selection::Enemy(i),
                body(
                    vec2(
                        enemy.patrol_left,
                        editor.draft.layout.floor_y - size.y / 2.0,
                    ),
                    size,
                ),
                RED,
            ));
        }
    }
    if let Some(boss) = &editor.draft.boss {
        if let Some(definition) = editor
            .content
            .boss_path(&boss.definition)
            .and_then(|p| editor.content.bosses.get(&p))
        {
            markers.push((
                Selection::Boss,
                body(boss.position.into(), definition.size.into()),
                PURPLE,
            ));
        }
    }
    for (i, item) in editor.draft.layout.items.iter().enumerate() {
        markers.push((
            Selection::Item(i),
            body(item.position.into(), ITEM_SIZE),
            GOLD,
        ));
    }
    for (i, charm) in editor.draft.layout.charms.iter().enumerate() {
        let [r, g, b, _] = editor.charm_swatch(&charm.charm);
        markers.push((
            Selection::Charm(i),
            body(charm.position.into(), CHARM_SIZE),
            Color::from_rgba(r, g, b, 255),
        ));
    }
    for (i, slot) in editor.draft.layout.slots.iter().enumerate() {
        markers.push((
            Selection::Slot(i),
            body(slot.position.into(), ITEM_SIZE),
            SLOT,
        ));
    }
    for (i, hazard) in editor.draft.layout.hazards.iter().enumerate() {
        markers.push((Selection::Hazard(i), hazard.rect(), HAZARD));
    }
    markers.extend(super::puzzle_markers::markers(editor));
    for (i, exit) in editor.draft.layout.exits.iter().enumerate() {
        markers.push((
            Selection::Exit(i),
            exit.exit().zone(editor.draft.layout.rect()),
            if exit.is_door() { ORANGE } else { GREEN },
        ));
    }
    markers.push((
        Selection::Spawn,
        body(editor.draft.layout.spawn.into(), vec2(32.0, 48.0)),
        SKYBLUE,
    ));
    // Where other rooms' exits arrive here. Not while linking, when only the exits are live.
    if !editor.link_active() {
        for inbound in editor.inbound_arrivals() {
            markers.push((
                Selection::Inbound {
                    room: inbound.room,
                    exit: inbound.exit,
                },
                body(inbound.position, vec2(32.0, 48.0)),
                if inbound.error.is_some() { RED } else { PURPLE },
            ));
        }
    }
    // Linking: where the player will arrive next to the selected exit of the open room.
    if let Some(Selection::Exit(i)) = selected {
        if let Some(at) = editor.link_arrival(i) {
            markers.push((
                Selection::LinkArrival(i),
                body(at, vec2(32.0, 48.0)),
                PURPLE,
            ));
        }
    }
    if let Some(Selection::Enemy(i) | Selection::PatrolLeft(i) | Selection::PatrolRight(i)) =
        selected
    {
        if let Some(enemy) = editor.draft.enemies.get(i) {
            if let Ok(size) = editor.definitions.size(&enemy.definition) {
                let y = editor.draft.layout.floor_y - size.y - 14.0;
                for (selection, x, handle_y) in [
                    (Selection::PatrolLeft(i), enemy.patrol_left, y),
                    (Selection::PatrolRight(i), enemy.patrol_right, y - 24.0),
                ] {
                    markers.push((selection, body(vec2(x, handle_y), vec2(14.0, 20.0)), ORANGE));
                }
            }
        }
    }
    if let Some(Selection::Mover(i) | Selection::MoverEnd(i)) = selected {
        if let Some((_, far)) = editor.draft.mover_path(i) {
            markers.push((
                Selection::MoverEnd(i),
                body(far.center(), vec2(14.0, 14.0)),
                super::puzzle_markers::MOVER,
            ));
        }
    }
    markers
}

/// What a press on `marker` selects: the patrol handles select their enemy, the far end of a
/// path its moving platform, and the arrival of a link keeps the exit it belongs to selected.
pub(crate) fn selected_by_press(marker: Selection) -> Selection {
    match marker {
        Selection::PatrolLeft(i) | Selection::PatrolRight(i) => Selection::Enemy(i),
        Selection::LinkArrival(i) => Selection::Exit(i),
        Selection::MoverEnd(i) => Selection::Mover(i),
        other => other,
    }
}
