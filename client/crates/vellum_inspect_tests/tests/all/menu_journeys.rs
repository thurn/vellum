//! A frame check can tell whether the highlighted control fits. These journeys
//! also check that changing the window or leaving a page restores the right one.

use app_client::driver::Page;
use app_client::settings::FontScale;
use kit_ui::input::{Insets, KeyCode, Nav, Size, Window};
use vellum_inspect::locale::Locale;
use vellum_inspect::pages;
use vellum_inspect::runner::Test;
use vellum_protocol::protocol::Side;

fn start(window: Window, locale: Locale, font_scale: FontScale) -> Page {
    let mut page = Test {
        recording: "screen/start".to_owned(),
        seat: Side::YOU,
        size: window.size,
        scale: window.scale,
        profile: None,
        locale,
        font_scale,
    }
    .page()
    .unwrap();
    page.seek(&"end".parse().unwrap()).unwrap();
    page.still();
    page
}

fn check(page: &mut Page) {
    page.still();
    page.check();
}

fn down(page: &mut Page) {
    page.key(KeyCode::ArrowDown);
    check(page);
}

/// Moves down the main menu to Settings, by name, so a new action above it changes nothing.
fn settings(page: &mut Page) {
    page.nav_to(Nav::Down, "Settings");
    check(page);
}

fn focus(page: &mut Page) -> String {
    page.client_mut().handoff()["focus"]
        .as_str()
        .unwrap()
        .to_owned()
}

fn landscape() -> Window {
    Window {
        keyboard: 0.0,
        size_class: None,
        size: Size {
            width: 780.0,
            height: 360.0,
        },
        scale: 1.0,
        safe_area: Insets {
            left: 44.0,
            bottom: 21.0,
            ..Insets::default()
        },
    }
}

#[test]
fn each_home_action_restores_its_opener_in_long_and_japanese_locales() {
    for window in pages::pseudo_windows() {
        for locale in [Locale::Doubled, Locale::Japanese] {
            let mut page = start(window, locale, FontScale::Normal);
            check(&mut page);
            for name in ["Single Player", "Multiplayer", "Settings", "About"] {
                let label = locale.translate(name);
                page.nav_to(Nav::Down, &label);
                check(&mut page);
                let locator = format!("button \"{label}\"");
                page.find(&locator);
                page.key(KeyCode::Enter);
                check(&mut page);
                assert!(page.try_find(&locator).is_err());
                page.key(KeyCode::Escape);
                check(&mut page);
                assert!(page.focus().1);
                assert_eq!(focus(&mut page), label);
            }
        }
    }
}

#[test]
fn keyboard_cancels_the_resolution_list_then_restores_settings_on_home() {
    let regular = pages::pseudo_windows()
        .into_iter()
        .find(|window| window.size_class == Some(kit_base::data::profiles::SizeClass::Regular))
        .unwrap();
    for &scale in FontScale::ALL {
        let mut page = start(regular, Locale::English, scale);
        settings(&mut page);
        page.key(KeyCode::Enter);
        check(&mut page);
        page.key(KeyCode::Tab);
        check(&mut page);
        for name in ["FPS Limit", "Full Screen", "Resolution"] {
            down(&mut page);
            assert_eq!(focus(&mut page), name);
        }
        page.key(KeyCode::Enter);
        check(&mut page);
        down(&mut page);
        assert_eq!(focus(&mut page), "1224 x 765");

        page.key(KeyCode::Escape);
        check(&mut page);
        assert_eq!(focus(&mut page), "Resolution");
        page.key(KeyCode::Escape);
        check(&mut page);
        assert_eq!(focus(&mut page), "Settings");
        page.find("button \"Single Player\"");
    }
}

#[test]
fn a_mouse_can_open_the_directory_and_close_each_page_in_short_landscape() {
    let mut page = start(landscape(), Locale::English, FontScale::Percent150);
    page.resize(landscape());
    check(&mut page);
    for name in ["About", "Developer Tools"] {
        page.press(&format!("button \"{name}\""));
        check(&mut page);
    }
    page.find("button \"Gallery\"");
    for name in ["Developer Tools", "About"] {
        page.press("button \"close\"");
        check(&mut page);
        page.find(&format!("button \"{name}\""));
    }
}

#[test]
fn the_motion_list_keeps_its_choice_on_rotation_and_cancels_without_saving() {
    use kit_base::data::profiles::SizeClass;
    for portrait in pages::Windows::Class(SizeClass::Compact).windows() {
        if portrait.size.height < portrait.size.width {
            continue;
        }
        let mut page = start(portrait, Locale::English, FontScale::Percent150);
        settings(&mut page);
        page.key(KeyCode::Enter);
        check(&mut page);
        page.key(KeyCode::Tab);
        page.key(KeyCode::Tab);
        down(&mut page);
        assert_eq!(focus(&mut page), "Reduce Motion");
        page.key(KeyCode::Enter);
        check(&mut page);
        down(&mut page);
        let pending = focus(&mut page);
        page.resize(landscape());
        check(&mut page);
        assert_eq!(focus(&mut page), pending);
        page.key(KeyCode::Escape);
        check(&mut page);
        assert_eq!(focus(&mut page), "Reduce Motion");
        page.key(KeyCode::Enter);
        check(&mut page);
        assert_eq!(focus(&mut page), "System");
    }
}
