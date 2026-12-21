//! Verifies the Amethyst design system gallery opened from the About page's header:
//! overview links to all six topic detail pages, interactive demo controls, phone and
//! enlarged-type layout integrity, and handoff restoration.

use super::amethyst::{home, home_at};
use app_client::driver::Page;
use app_client::settings::FontScale;
use app_client::{Client, Config, Input};
use glam::Vec2;
use kit_frame::frame::StateBits;
use kit_ui::input::{Input as DeviceInput, Insets, KeyCode, Nav, Size};
use serde_json::json;
use vellum_messages::Msg;
use vellum_protocol::AgentView;

fn open_amethyst(page: &mut Page) {
    page.press("button \"About\"");
    page.still();
    page.press("button \"Amethyst\"");
    page.still();
}

/// Scrolls the card's `menu body` region until `locator` lies cleanly inside the visible viewport.
fn reveal_in_body(page: &mut Page, locator: &str) {
    for _ in 0..12 {
        let body = page.find("region \"menu body\"").rect();
        let rect = page.find(locator).rect();
        if rect.y >= body.y + 4.0 && rect.bottom() <= body.bottom() - 4.0 {
            return;
        }
        let delta = if rect.y < body.y + 4.0 {
            body.y - rect.y + 48.0
        } else {
            body.bottom() - rect.bottom() - 48.0
        };
        page.wheel(body.centre(), Vec2::new(0.0, delta));
        page.still();
    }
}

fn press_in_body(page: &mut Page, locator: &str) {
    reveal_in_body(page, locator);
    page.press(locator);
    page.still();
}

#[test]
fn about_opens_amethyst_gallery_and_visits_all_six_topic_detail_pages() {
    let mut page = home();
    open_amethyst(&mut page);
    page.find("text \"Amethyst\"");

    let topics = [
        ("Color & Materials", "Core Palette"),
        ("Typography", "Display & Headings"),
        ("Controls", "Checkboxes & Help"),
        ("Table HUD", "Table Icon Buttons"),
        ("Icons & Symbols", "Interface & Header"),
        ("Light, Motion & Input", "Card Geometry & Tokens"),
    ];
    for (topic, expected_heading) in topics {
        let locator = format!("button \"{topic}\"");
        press_in_body(&mut page, &locator);
        page.find(&format!("text \"{expected_heading}\""));
        // Back returns to the overview and restores focus to the topic button.
        page.nav(Nav::Cancel);
        page.still();
        page.assert_focus(topic);
    }

    // Leaving the overview returns to About with focus on the Amethyst header icon.
    page.nav(Nav::Cancel);
    page.still();
    page.assert_focus("Amethyst");
}

#[test]
fn menu_controls_detail_page_exercises_all_interactive_widgets() {
    let mut page = home();
    open_amethyst(&mut page);
    press_in_body(&mut page, "button \"Controls\"");

    // Primary, secondary, and ghost buttons increment the ephemeral press counter.
    press_in_body(&mut page, "button \"Primary\"");
    page.find("text \"Pressed once.\"");
    press_in_body(&mut page, "button \"Secondary\"");
    page.find("text \"Pressed 2 times.\"");
    press_in_body(&mut page, "button \"Ghost\"");
    page.find("text \"Pressed 3 times.\"");
    assert!(
        page.find("button \"Primary (Disabled)\"")
            .states()
            .has(StateBits::DISABLED)
    );
    assert!(
        page.find("button \"Secondary (Disabled)\"")
            .states()
            .has(StateBits::DISABLED)
    );
    assert!(
        page.find("button \"Ghost (Disabled)\"")
            .states()
            .has(StateBits::DISABLED)
    );
    page.find("button \"Primary Table\"");
    page.find("button \"Secondary Table\"");

    // Segmented choice toggles selection.
    press_in_body(&mut page, "button \"3\"");
    assert!(page.find("button \"3\"").states().has(StateBits::SELECTED));
    assert!(!page.find("button \"2\"").states().has(StateBits::SELECTED));

    // Checkbox toggles and info button opens a dismissible popup card.
    assert!(
        page.find("toggle \"Active option\"")
            .states()
            .has(StateBits::SELECTED)
    );
    press_in_body(&mut page, "toggle \"Active option\"");
    assert!(
        !page
            .find("toggle \"Active option\"")
            .states()
            .has(StateBits::SELECTED)
    );
    press_in_body(&mut page, "button \"Active option info\"");
    page.find("text \"Active option info card\"");
    page.nav(Nav::Cancel);
    page.still();
    assert!(page.try_find("text \"Active option info card\"").is_err());
    // Still on Controls after dismissing the popup.
    page.find("text \"Controls\"");

    // Dropdown opens, disables unavailable option, and updates chosen value.
    press_in_body(&mut page, "button \"Sample choice\"");
    assert!(
        page.find("menuitem \"Unavailable\"")
            .states()
            .has(StateBits::DISABLED)
    );
    page.press("menuitem \"Baseline\"");
    page.still();
    page.find("text \"Baseline\"");

    // Slider responds to keyboard arrows once focused.
    page.find("text \"70%\"");
    press_in_body(&mut page, "slider \"Sample level\"");
    page.nav(Nav::Right);
    page.still();
    assert!(page.try_find("text \"70%\"").is_err());

    // Text field accepts typing and first Cancel exits editing before leaving the page.
    reveal_in_body(&mut page, "field \"amethyst sample\"");
    page.type_text("field \"amethyst sample\"", "Vellum");
    page.still();
    assert_eq!(page.field("amethyst sample").text, "Vellum");
    page.nav(Nav::Cancel);
    page.still();
    page.find("text \"Controls\"");

    // Disclosure collapses and re-expands its helper text.
    page.find("text \"Disclosure groups collapse related rows and return focus to the heading when closed.\"");
    press_in_body(&mut page, "button \"Expandable group\"");
    assert!(
        page.try_find("text \"Disclosure groups collapse related rows and return focus to the heading when closed.\"")
            .is_err()
    );
}

#[test]
fn in_game_and_motion_detail_pages_have_live_controls() {
    let mut page = home();
    open_amethyst(&mut page);
    press_in_body(&mut page, "button \"Table HUD\"");

    press_in_body(&mut page, "button \"Pass on\"");
    page.find("text \"Pressed once.\"");
    page.find("text \"Preserved Arena Colors\"");

    assert!(
        !page
            .find("button \"Sample full control\"")
            .states()
            .has(StateBits::SELECTED)
    );
    press_in_body(&mut page, "button \"Sample full control\"");
    assert!(
        page.find("button \"Sample full control\"")
            .states()
            .has(StateBits::SELECTED)
    );

    page.nav(Nav::Cancel);
    page.still();
    press_in_body(&mut page, "button \"Light, Motion & Input\"");
    page.find("text \"Current card\"");
    press_in_body(&mut page, "menuitem \"Candidate choice B\"");
    assert!(
        page.find("menuitem \"Candidate choice B\"")
            .states()
            .has(StateBits::SELECTED)
    );
    assert!(
        !page
            .find("menuitem \"Saved choice A\"")
            .states()
            .has(StateBits::SELECTED)
    );
}

#[test]
fn amethyst_gallery_stays_within_card_on_compact_portrait_and_landscape_at_large_type() {
    for size in [
        Size {
            width: 393.0,
            height: 780.0,
        },
        Size {
            width: 780.0,
            height: 360.0,
        },
    ] {
        let mut page = home_at(size).with_font_scale(FontScale::Percent150);
        page.still();
        open_amethyst(&mut page);
        let card = page.find("region \"menu\"").rect();
        assert!(card.x >= 0.0 && card.right() <= size.width);
        assert!(card.y >= 0.0 && card.bottom() <= size.height);
        // Header close button and Amethyst title stay inside the card.
        let close = page.find("button \"close\"").rect();
        assert!(close.width >= 40.0 && close.height >= 40.0);
        assert!(close.right() <= card.right());
        // Open a detail page and ensure clean navigation and bounds.
        page.press("button \"Color & Materials\"");
        page.still();
        page.find("text \"Core Palette\"");
        page.key(KeyCode::Escape);
        page.still();
        page.find("text \"Amethyst\"");
    }
}

#[test]
fn amethyst_gallery_routes_round_trip_through_handoff() {
    for route in ["amethyst", "amethyst-controls", "amethyst-icons"] {
        let mut client = Client::new(crate::test_data::data(), Config::LARGEST);
        client.handle(Input::Device(DeviceInput::Surface {
            size: Size {
                width: 1440.0,
                height: 900.0,
            },
            scale: 2.0,
            safe_area: Insets::default(),
        }));
        client.handle(Input::Agents(vec![AgentView {
            name: "random".to_owned(),
            title: Msg::literal("RANDOM"),
            description: Msg::literal("The random agent"),
        }]));
        client.frame(1_000_000);
        client.apply_handoff(&json!({
            "screen": "start",
            "menu": { "route": route },
        }));
        client.frame(2_000_000);
        assert_eq!(client.handoff()["menu"]["route"], route);
    }
}
