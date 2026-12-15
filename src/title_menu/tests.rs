use macroquad::math::Vec2;

use super::*;

const VIEW: Vec2 = Vec2::new(960.0, 540.0);

#[test]
fn the_buttons_are_play_settings_and_quit_and_play_starts_selected() {
    assert_eq!(
        TitleItem::ALL.map(TitleItem::label),
        ["Play", "Settings", "Quit"]
    );
    assert_eq!(TitleMenu::default().selected_item(), TitleItem::Play);
}

#[test]
fn the_selection_wraps_in_both_directions() {
    let mut menu = TitleMenu::default();
    menu.step(-1);
    assert_eq!(menu.selected_item(), TitleItem::Quit);
    menu.step(1);
    assert_eq!(menu.selected_item(), TitleItem::Play);
    menu.step(1);
    assert_eq!(menu.selected_item(), TitleItem::Settings);
    menu.step(7);
    assert_eq!(menu.selected_item(), TitleItem::Quit);
    menu.step(0);
    assert_eq!(menu.selected_item(), TitleItem::Quit);
    menu.step(i32::MIN);
    menu.step(i32::MAX);
    assert!(TitleItem::ALL.contains(&menu.selected_item()));
}

#[test]
fn resting_the_mouse_on_a_button_selects_it() {
    let mut menu = TitleMenu::default();
    menu.select(TitleItem::Quit);
    assert_eq!(menu.selected_item(), TitleItem::Quit);
}

#[test]
fn the_buttons_are_centered_and_stacked_under_the_title() {
    for view in [
        VIEW,
        Vec2::new(1280.0, 720.0),
        Vec2::new(640.0, 360.0),
        Vec2::new(1920.0, 540.0),
    ] {
        let buttons = button_rects(view);
        for (_, rect) in buttons {
            assert!((rect.center().x - view.x / 2.0).abs() < 0.01);
            assert!(rect.y >= 0.0 && rect.bottom() <= view.y);
        }
        for pair in buttons.windows(2) {
            assert!(pair[0].1.bottom() < pair[1].1.y);
        }
        let size = Vec2::new(360.0, 72.0);
        let title = title_origin(view, size);
        assert!((title.x + size.x / 2.0 - view.x / 2.0).abs() < 0.01);
        assert!(title.y >= 0.0 && title.y + size.y < buttons[0].1.y);
    }
}

#[test]
fn item_at_finds_the_button_under_a_point_and_misses_gaps_and_the_outside() {
    let buttons = button_rects(VIEW);
    for (item, rect) in buttons {
        assert_eq!(item_at(VIEW, rect.center()), Some(item));
    }
    let gap = Vec2::new(buttons[0].1.center().x, buttons[0].1.bottom() + 1.0);
    for point in [Vec2::ZERO, VIEW, gap] {
        assert_eq!(item_at(VIEW, point), None);
    }
}
