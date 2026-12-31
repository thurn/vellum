//! A single frame cannot show whether changing a setting kept the right
//! scroll position, closed its list or saved an independent host preference.

mod bindings;
mod preferences;

use super::amethyst::home;
use super::flat_layer::find;
use app_client::command::Request;
use app_client::driver::Page;
use app_client::settings::{FontScale, RenderScale, Settings, WindowMode, WindowSize};
use app_screens::screens::settings::Message;
use kit_frame::frame::{Role, StateBits};
use kit_ui::element::Action;
use kit_ui::input::{KeyCode, Nav};

fn page() -> Page {
    let mut page = home();
    page.nav_to(Nav::Down, "Settings");
    page.nav(Nav::Confirm);
    focused(&mut page, "Auto Tap");
    page
}

fn focused(page: &mut Page, name: &str) {
    page.assert_focus(name);
    let body = page.find("region \"menu body\"").rect();
    let row = page.focus().0.unwrap().rect;
    assert!(row.y >= body.y && row.bottom() <= body.bottom());
}

fn saved(page: &mut Page) -> Option<Settings> {
    std::iter::from_fn(|| page.client_mut().next_request())
        .filter_map(|request| match request {
            Request::SaveSettings(settings) => Some(settings),
            _ => None,
        })
        .last()
}

// The generic checks do not measure the painted disc's clearance from the inner frame,
// and the outside edge of the touch target must still dismiss the menu.
#[test]
fn portrait_menu_close_marks_clear_the_inner_frame() {
    use super::flat_layer::edges;
    use kit_ui::input::{Insets, Size, Window};

    let size = Size {
        width: 393.0,
        height: 852.0,
    };
    let mut page = super::amethyst::home_at(size);
    page.resize(Window {
        size,
        scale: 3.0,
        safe_area: Insets {
            top: 59.0,
            bottom: 34.0,
            ..Insets::default()
        },
        ..Window::default()
    });
    for screen in ["Settings", "About"] {
        let opener = format!("button \"{screen}\"");
        page.press(&opener);
        page.still();

        let frame = page.frame();
        let panel = find(frame, Role::Region, "menu");
        let close = find(frame, Role::Button, "close");
        let glass = frame.resolved[panel + 1];
        assert_eq!(glass.parent as usize, panel);
        let disc = frame.resolved[close + 1];
        assert_eq!(disc.parent as usize, close);
        let (_, glass_top, glass_right, _) = edges(frame, panel + 1);
        let (_, disc_top, disc_right, _) = edges(frame, close + 1);
        let right_gap = glass_right - disc_right;
        let top_gap = disc_top - glass_top;
        assert!(
            right_gap >= 12.0 && top_gap >= 12.0,
            "{screen} close disc has {right_gap} points on the right and {top_gap} above"
        );

        let (left, top, right, bottom) = edges(frame, close);
        assert_eq!((right - left, bottom - top), (44.0, 44.0));
        super::touch::tap(
            page.client_mut(),
            0,
            glam::Vec2::new(right - 2.0, f32::midpoint(top, bottom)),
        );
        page.still();
        assert!(page.try_find("button \"close\"").is_err());
        assert!(page.try_find(&opener).is_ok());
    }
}

// The frame checks sample centers. Only a real touch can distinguish
// opening help from changing the setting on opposite sides of this edge, or
// show that the card closes on a second tap or a tap elsewhere without
// changing what is under that tap.
#[test]
fn a_touch_pins_the_info_card_until_a_second_tap_or_a_tap_elsewhere() {
    use kit_ui::input::{Size, Window};
    let mut page = page();
    page.resize(Window {
        size: Size {
            width: 780.0,
            height: 360.0,
        },
        ..Window::default()
    });
    preferences::reporting(&mut page);
    let card = |page: &mut Page| page.try_find(CRASH_CARD).is_ok();
    let tap = |page: &mut Page, at: glam::Vec2| {
        super::touch::tap(page.client_mut(), 0, at);
        page.still();
    };
    let info = page.find("button \"Send crash reports info\"").rect();
    assert!(info.width >= 40.0 && info.height >= 40.0);
    let middle = info.y + info.height / 2.0;
    tap(&mut page, glam::Vec2::new(info.x + 2.0, middle));
    assert!(card(&mut page));
    assert!(saved(&mut page).is_none());
    tap(&mut page, glam::Vec2::new(info.x + 2.0, middle));
    assert!(!card(&mut page));
    tap(&mut page, glam::Vec2::new(info.x + 2.0, middle));
    assert!(card(&mut page));
    // A tap on the setting's own label, outside the card, only closes the card.
    tap(&mut page, glam::Vec2::new(info.x - 2.0, middle));
    assert!(!card(&mut page));
    assert!(saved(&mut page).is_none());
    tap(&mut page, glam::Vec2::new(info.x - 2.0, middle));
    assert!(saved(&mut page).unwrap().collect_crash_reports);
}

// The "text overlaps nothing" check leaves out a control with no fill or rim that holds no
// element, and the (i) button of a reporting row is one: it draws only its glyph. So no frame
// check sees its 40-point target lie over the end of the row's caption, or its glyph drift away
// from the last line's text and cap-height center, and this test does.
#[test]
fn a_reporting_row_s_info_button_starts_where_its_caption_ends() {
    use super::flat_layer::edges;
    use kit_base::tokens::type_style;
    use kit_frame::frame::Material;
    use kit_ui::input::{Size, Window};
    let cap_ratio = {
        let style = type_style::CAPTION;
        let face = usize::from(style.font.face(style.weight, style.italic));
        kit_text::text::cap_height(kit_text::text::fonts::ALL[face].data)
            .expect("CAPTION font cap height")
    };
    for (width, height) in [
        (1440.0, 900.0),
        (1600.0, 900.0),
        (1180.0, 820.0),
        (780.0, 360.0),
    ] {
        let mut page = page();
        page.client_mut().set_looking(true);
        page.client_mut()
            .handle(app_client::Input::Device(kit_ui::input::Input::Assets(
                kit_ui::input::AssetReady::Icons {
                    page: 1,
                    cells: vec![kit_ui::input::IconCell {
                        icon: kit_ui::widgets::icons::INFO,
                        size: kit_ui::widgets::icons::BUTTON_SIDE,
                        rect: [0, 0, 44, 44],
                        shadow: 0,
                    }],
                },
            )));
        page.resize(Window {
            size: Size { width, height },
            ..Window::default()
        });
        preferences::reporting(&mut page);
        let frame = page.frame();
        for row in ["Send crash reports", "Send gameplay logs"] {
            let caption = find(frame, Role::Text, row);
            let line = (frame.lines.iter())
                .rfind(|line| line.element as usize == caption)
                .unwrap_or_else(|| panic!("{row}'s caption is drawn at {width}x{height}"));
            let end = line.rect.right();
            let button = find(frame, Role::Button, &format!("{row} info"));
            let (left, top, right, bottom) = edges(frame, button);
            assert!(
                left >= end - 0.5,
                "{row} info starts at {left}, before its caption ends at {end}, at {width}x{height}"
            );
            let (icon, _) = frame
                .draws
                .iter()
                .zip(&frame.owners)
                .find(|(draw, owner)| {
                    **owner as usize == button && draw.material == Material::Icon as u8
                })
                .unwrap_or_else(|| panic!("{row} info icon is drawn at {width}x{height}"));
            let project = |corner: glam::Vec3| {
                let m = &icon.model;
                let world = glam::Vec3::new(
                    m[0] * corner.x + m[1] * corner.y + m[2] * corner.z + m[3],
                    m[4] * corner.x + m[5] * corner.y + m[6] * corner.z + m[7],
                    m[8] * corner.x + m[9] * corner.y + m[10] * corner.z + m[11],
                );
                let clip = frame.view_projection * world.extend(1.0);
                let ndc = clip.truncate() / clip.w;
                glam::Vec2::new(
                    f32::midpoint(ndc.x, 1.0) * width,
                    f32::midpoint(1.0, -ndc.y) * height,
                )
            };
            let a = project(glam::Vec3::new(-0.5, -0.5, 0.0));
            let b = project(glam::Vec3::new(0.5, 0.5, 0.0));
            let icon_left = a.x.min(b.x);
            let icon_right = a.x.max(b.x);
            let icon_center_y = f32::midpoint(a.y, b.y);
            assert!(
                icon_left >= left - 0.5 && icon_right <= right + 0.5,
                "{row} info glyph [{icon_left}, {icon_right}] leaves target [{left}, {right}] at {width}x{height}"
            );
            assert!(
                icon_left <= end + 3.0,
                "{row} info glyph starts at {icon_left}, too far past caption end {end}, at {width}x{height}"
            );
            let cap_center_y = line.baseline - (cap_ratio * line.size) / 2.0;
            assert!(
                (icon_center_y - cap_center_y).abs() <= 1.0,
                "{row} info glyph center y {icon_center_y} differs from cap center y {cap_center_y} (target [{top}, {bottom}]) at {width}x{height}"
            );
        }
    }
}

// At larger text the caption wraps, and the (i) button's 40-point target is taller than the last
// line it stands beside, so centred on that line it covered the words of the line above, and
// started at that line it reached past the row into the next one.
#[test]
fn a_wrapped_reporting_row_s_info_button_keeps_off_its_caption_and_the_next_row() {
    use super::flat_layer::edges;
    let mut wrapped = 0;
    for scale in [
        FontScale::Percent115,
        FontScale::Percent130,
        FontScale::Percent150,
    ] {
        let mut page = home().with_font_scale(scale);
        page.nav_to(Nav::Down, "Settings");
        page.nav(Nav::Confirm);
        preferences::reporting(&mut page);
        let frame = page.frame();
        for row in ["Send crash reports", "Send gameplay logs"] {
            let caption = find(frame, Role::Text, row);
            let button = find(frame, Role::Button, &format!("{row} info"));
            let (left, top, right, bottom) = edges(frame, button);
            let lines: Vec<_> = (frame.lines.iter())
                .filter(|line| line.element as usize == caption)
                .map(|line| line.rect)
                .collect();
            wrapped += usize::from(lines.len() > 1);
            let (_, _, _, row_bottom) = edges(frame, find(frame, Role::Toggle, row));
            assert!(
                bottom <= row_bottom + 1.0,
                "{row} info ends at {bottom}, past its row's end at {row_bottom}, at {scale:?}"
            );
            for line in lines {
                let clear = line.right() <= left + 1.0
                    || right <= line.x + 1.0
                    || line.bottom() <= top + 1.0
                    || bottom <= line.y + 1.0;
                assert!(
                    clear,
                    "{row} info [{left}, {top}, {right}, {bottom}] covers its caption's line {line:?} at {scale:?}"
                );
            }
        }
    }
    assert!(wrapped > 0, "some caption wraps at a larger font scale");
}

/// The card that a press on the crash reports row's information button pins open.
const CRASH_CARD: &str = "region \"Send crash reports info card\"";

/// The web pages the client asked the host to open.
fn opened(page: &mut Page) -> Vec<String> {
    std::iter::from_fn(|| page.client_mut().next_request())
        .filter_map(|request| match request {
            Request::OpenUrl(url) => Some(url),
            _ => None,
        })
        .collect()
}

#[test]
fn both_reporting_cards_open_the_privacy_policy() {
    let mut page = page();
    preferences::reporting(&mut page);
    for row in ["Send crash reports", "Send gameplay logs"] {
        page.press(&format!("button \"{row} info\""));
        page.still();
        let card = format!("region \"{row} info card\"");
        page.press("button \"Privacy Policy\"");
        page.still();
        assert_eq!(
            opened(&mut page),
            ["https://www.playvellum.com/privacy.html"]
        );
        page.find(&card);
        page.nav(Nav::Cancel);
        page.still();
        assert!(page.try_find(&card).is_err());
    }
}

#[test]
fn section_navigation_keeps_gameplay_graphics_and_input_on_one_page() {
    let mut page = page();
    assert!(page.try_find("button \"Gameplay\"").is_err());
    assert!(page.try_find("button \"Auto Tap info\"").is_err());
    let top = page.find("button \"close\"").rect();
    page.nav(Nav::Confirm);
    assert!(!saved(&mut page).unwrap().stops.auto_tap);
    page.key(KeyCode::Tab);
    focused(&mut page, "Quality Level");
    page.key(KeyCode::Tab);
    focused(&mut page, "Font Scale");
    page.key_to(KeyCode::Tab, "Move up (Keyboard)");
    focused(&mut page, "Move up (Keyboard)");
    assert_eq!(page.find("button \"close\"").rect(), top);
    page.nav(Nav::Cancel);
    focused(&mut page, "Settings");
}

#[test]
fn settings_hides_window_controls_and_bindings_on_handhelds() {
    use kit_ui::input::{Input as DeviceInput, Size};

    let tablet = Size {
        width: 1180.0,
        height: 820.0,
    };
    let compact = Size {
        width: 390.0,
        height: 844.0,
    };
    for (size, handheld, shows_host_controls) in [
        (tablet, true, false),
        (compact, true, false),
        (compact, false, false),
        (tablet, false, true),
    ] {
        let mut page = super::amethyst::home_at(size);
        page.give_input(app_client::Input::Device(DeviceInput::Platform {
            mac: false,
            handheld,
        }));
        page.nav_to(Nav::Down, "Settings");
        page.nav(Nav::Confirm);
        let frame = page.frame();
        let shows = |role, name| {
            frame
                .resolved
                .iter()
                .any(|element| element.role == role && frame.name(element.name) == name)
        };
        for (role, name) in [
            (Role::Button, "FPS Limit"),
            (Role::Toggle, "Full Screen"),
            (Role::Button, "Resolution"),
            (Role::Toggle, "Mute in background"),
            (Role::Custom("section"), "Input"),
            (Role::Button, "Move up (Keyboard)"),
        ] {
            assert_eq!(
                shows(role, name),
                shows_host_controls,
                "{size:?} handheld={handheld}: {name}"
            );
        }
        for (role, name) in [
            (Role::Toggle, "Auto Tap"),
            (Role::Button, "Quality Level"),
            (Role::Toggle, "FPS monitor"),
            (Role::Button, "Font Scale"),
            (Role::Toggle, "Mute"),
            (Role::Toggle, "Send gameplay logs"),
        ] {
            assert!(shows(role, name), "{size:?} handheld={handheld}: {name}");
        }
    }
}

#[test]
fn resolution_switches_between_independent_render_scale_and_window_size_choices() {
    let mut page = page();
    page.key(KeyCode::Tab);
    page.nav_to(Nav::Down, "Full Screen");
    focused(&mut page, "Full Screen");
    page.nav(Nav::Down);
    focused(&mut page, "Resolution");
    page.nav(Nav::Confirm);
    page.nav_to(Nav::Down, "1360 x 765");
    page.nav(Nav::Confirm);
    focused(&mut page, "Resolution");
    assert_eq!(
        saved(&mut page).unwrap().render_scale,
        RenderScale::Percent85
    );
    page.nav(Nav::Up);
    focused(&mut page, "Full Screen");
    page.nav(Nav::Confirm);
    focused(&mut page, "Full Screen");
    assert_eq!(saved(&mut page).unwrap().window_mode, WindowMode::Windowed);
    page.nav(Nav::Down);
    page.nav(Nav::Confirm);
    page.nav_to(Nav::Down, "1920 x 1080");
    page.nav(Nav::Confirm);
    focused(&mut page, "Resolution");
    assert_eq!(saved(&mut page).unwrap().window_size, WindowSize::Hd1080);
    page.nav(Nav::Up);
    page.nav(Nav::Confirm);
    focused(&mut page, "Full Screen");
    let saved = saved(&mut page).unwrap();
    assert_eq!(saved.window_mode, WindowMode::Fullscreen);
    assert_eq!(saved.window_size, WindowSize::Hd1080);
    assert_eq!(saved.render_scale, RenderScale::Percent85);
    page.nav(Nav::Down);
    page.nav(Nav::Confirm);
    page.still();
    let frame = page.frame();
    assert!(
        frame.resolved[find(frame, Role::MenuItem, "1360 x 765")]
            .state
            .has(StateBits::SELECTED)
    );
    page.nav(Nav::Cancel);
    focused(&mut page, "Resolution");
}

#[test]
fn enlarging_text_reflows_around_the_font_scale_row() {
    let mut page = page();
    page.key(KeyCode::Tab);
    page.key(KeyCode::Tab);
    focused(&mut page, "Font Scale");
    let row = page.focus().0.unwrap().rect;
    page.nav(Nav::Confirm);
    page.nav_to(Nav::Down, "150%");
    page.nav(Nav::Confirm);
    focused(&mut page, "Font Scale");
    assert_eq!(saved(&mut page).unwrap().font_scale, FontScale::Percent150);
    let current = page.focus().0.unwrap().rect;
    assert!((row.y - current.y).abs() <= current.height);
    page.nav(Nav::Down);
    focused(&mut page, "Reduce Motion");
}

#[test]
fn enhanced_stays_visible_but_disabled_on_an_unsupported_renderer() {
    let mut page = page();
    page.client_mut()
        .dispatch(&Action::new(Message::EnhancedAvailable(false)));
    page.key(KeyCode::Tab);
    focused(&mut page, "Quality Level");
    page.find("text \"Enhanced unavailable\"");
    page.nav(Nav::Confirm);
    page.still();
    let frame = page.frame();
    assert!(
        frame.resolved[find(frame, Role::MenuItem, "Enhanced")]
            .state
            .has(StateBits::DISABLED)
    );
}

#[test]
fn the_controller_backs_out_of_the_resolution_list_before_leaving_settings() {
    use kit_ui::input::{NavPhase, PadButton, PadDirection, PadEvent, PadMove, PadStick};
    let mut page = home();
    let press = |page: &mut Page, button| {
        page.pad(PadEvent::Down(button));
        page.pad(PadEvent::Up(button));
        page.still();
    };
    let down = |page: &mut Page| {
        for phase in [NavPhase::Down, NavPhase::Up] {
            page.pad(PadEvent::Move(PadMove {
                stick: PadStick::DPad,
                direction: PadDirection::Down,
                phase,
            }));
        }
    };
    // Single Player, then Multiplayer, then Settings.
    down(&mut page);
    down(&mut page);
    press(&mut page, PadButton::South);
    focused(&mut page, "Auto Tap");
    press(&mut page, PadButton::RightShoulder);
    focused(&mut page, "Quality Level");
    for name in ["FPS Limit", "Full Screen", "Resolution"] {
        down(&mut page);
        focused(&mut page, name);
    }
    press(&mut page, PadButton::South);
    down(&mut page);
    focused(&mut page, "1360 x 765");
    press(&mut page, PadButton::East);
    focused(&mut page, "Resolution");
    assert!(saved(&mut page).is_none());
    press(&mut page, PadButton::East);
    focused(&mut page, "Settings");
}

// Frame checks see either a live sheet or a story. Only a capture followed by playback
// can show that the same controls, values and binding prompts survive the file.
fn check_story(page: &mut Page) {
    use game_probe::story::{Body, Story};
    use kit_base::data::profiles::SizeClass;
    use kit_probe::story::Header;
    use kit_ui::element::Element;
    use kit_ui::input::Window;

    fn controls(element: &Element, out: &mut Vec<String>) {
        if element.press.is_some() {
            out.push(format!("{} selected={}", element.name, element.selected));
        }
        if let Some(text) = &element.text {
            out.push(text.clone());
        }
        for child in &element.children {
            controls(child, out);
        }
    }

    let header = Header {
        size_class: SizeClass::Regular,
        window: page.size(),
    };
    let source = page.settings_story().write(header, None);
    let story = Story::parse(&source).unwrap();
    let Body::Settings(settings) = story.body else {
        panic!("expected settings")
    };
    let window = Window {
        size: story.header.window,
        scale: settings.scale.unwrap(),
        ..Window::default()
    };
    let replay = app_client::driver::settings_element(&settings, window, page.data());
    let mut before = Vec::new();
    let mut after = Vec::new();
    controls(&page.feature_element("settings").unwrap(), &mut before);
    controls(&replay, &mut after);
    assert!(!before.is_empty());
    assert_eq!(before, after, "{source}");
}

#[test]
fn a_settings_story_preserves_the_host_at_the_same_window_size() {
    use kit_ui::input::Input as DeviceInput;

    let mut page = page();
    for (mac, handheld) in [(true, false), (false, true), (false, false)] {
        page.give_input(app_client::Input::Device(DeviceInput::Platform {
            mac,
            handheld,
        }));
        page.still();
        check_story(&mut page);
    }
}

#[test]
fn a_settings_story_preserves_the_binding_cell_and_conflicting_key() {
    let mut page = page();
    page.key_to(KeyCode::Tab, "Move up (Keyboard)");
    page.nav(Nav::Confirm);
    page.still();
    page.find("text \"Press a key\"");
    check_story(&mut page);
    page.key(KeyCode::ArrowDown);
    page.still();
    page.find("text \"Move down uses ArrowDown. Press again to take it.\"");
    check_story(&mut page);
}

#[test]
fn a_settings_story_preserves_a_controller_edit() {
    use kit_ui::input::{PadButton, PadEvent};

    let mut page = page();
    page.key_to(KeyCode::Tab, "Move up (Keyboard)");
    page.nav(Nav::Right);
    page.nav(Nav::Confirm);
    page.still();
    page.find("text \"Press a button\"");
    check_story(&mut page);
    page.pad(PadEvent::Down(PadButton::DPadDown));
    page.pad(PadEvent::Up(PadButton::DPadDown));
    page.still();
    check_story(&mut page);
}
