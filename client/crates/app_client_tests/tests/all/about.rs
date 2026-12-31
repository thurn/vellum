//! Layout checks cannot inspect the host requests, change the recording list
//! midway through a visit or follow a shortcut back to the directory.

use super::amethyst::home;
use app_client::command::Request;
use app_client::driver::Page;
use app_client::settings::{FontScale, Settings};
use app_client::{Input, PeerLink};
use glam::Vec2;
use kit_ui::input::{Insets, KeyCode, Nav, PadButton, PadEvent, Size, Window};

fn open_tools(page: &mut Page) {
    page.press("button \"About\"");
    page.still();
    page.press("button \"Developer Tools\"");
    page.still();
}

#[test]
fn about_follows_the_host_version_and_scrolls_through_the_license_notices() {
    let mut page = home();
    page.client_mut().set_build_commit("abcd123456789");
    page.press("button \"About\"");
    page.still();
    page.find("text \"abcd123\"");
    page.give_input(Input::Version(412));
    page.still();
    page.find("text \"v412\"");
    page.find("text \"Credits\"");
    assert!(page.tree().contains("Not Jam Music Pack"));
    let body = page.find("region \"menu body\"").rect();
    let point = body.centre();
    page.wheel(point, Vec2::new(0.0, -8000.0));
    page.still();
    let licenses_title = page.find("text \"Licenses\"").rect();
    assert!(licenses_title.y >= body.y && licenses_title.y < body.bottom());
    let tree = page.tree();
    assert!(tree.contains("Apache-2.0"));
    assert!(tree.contains("MIT License"));
    page.nav(Nav::Cancel);
    page.assert_focus("About");
}

#[test]
fn the_host_commit_and_release_stay_in_the_column_with_large_type() {
    let mut page = home().with_font_scale(FontScale::Percent150);
    page.still();
    page.client_mut().set_build_commit("abd6574f532eee");
    page.give_input(Input::Version(12345));
    page.press("button \"About\"");
    page.still();
    page.resize(Window {
        size: Size {
            width: 780.0,
            height: 360.0,
        },
        safe_area: Insets::default(),
        scale: page.scale(),
        keyboard: 0.0,
        size_class: None,
    });
    page.still();
    let width = page.find("region \"menu body\"").rect();
    for name in ["Vellum", "v12345", "abd6574"] {
        let part = page.find(&format!("text \"{name}\"")).rect();
        assert!(part.x >= width.x && part.right() <= width.right());
    }
}

#[test]
fn developer_settings_saves_the_relay_switch_and_goes_back() {
    let mut page = home();
    open_tools(&mut page);
    page.press("button \"Developer Settings\"");
    page.still();
    page.find("text \"None\"");
    page.press("toggle \"Always use relay\"");
    let saved = std::iter::from_fn(|| page.client_mut().next_request())
        .filter_map(|request| match request {
            Request::SaveSettings(settings) => Some(settings.always_relay),
            _ => None,
        })
        .last();
    assert_eq!(saved, Some(true));

    let link = |round_trip_ms| PeerLink {
        player: "Sam".to_owned(),
        relayed: true,
        round_trip_ms,
    };
    page.give_input(Input::Links(vec![link(None)]));
    page.still();
    page.find("text \"Relayed\"");
    page.give_input(Input::Links(vec![link(Some(84))]));
    page.still();
    page.find("text \"Relayed, 84 ms\"");
    page.nav(Nav::Cancel);
    page.assert_focus("Developer Settings");
}

#[test]
fn a_missing_recording_list_disables_the_shortcut() {
    let mut page = home();
    open_tools(&mut page);
    assert!(page.try_find("button \"Testing\"").is_err());
    page.key(KeyCode::T);
    page.still();
    page.find("button \"Gallery\"");
    page.key(KeyCode::G);
    page.still();
    page.find("region \"gallery\"");
    page.nav(Nav::Cancel);
    page.still();
    page.find("button \"Gallery\"");
    page.nav(Nav::Cancel);
    page.assert_focus("Developer Tools");
}

#[test]
fn available_recordings_add_testing_and_back_restores_the_tool_that_opened_it() {
    let mut page = home();
    open_tools(&mut page);
    page.give_input(Input::Recordings(vec!["sample".to_owned()]));
    page.still();
    page.press("button \"Testing\"");
    page.still();
    page.find("region \"testing\"");
    page.press("button \"Back\"");
    page.assert_focus("Testing");
    page.key(KeyCode::T);
    page.still();
    page.type_text("field \"filter\"", "sam");
    // The first Cancel finishes editing. The second leaves the tool.
    page.nav(Nav::Cancel);
    page.still();
    page.find("region \"testing\"");
    page.nav(Nav::Cancel);
    page.still();
    page.find("button \"Testing\"");
    page.give_input(Input::Recordings(Vec::new()));
    page.still();
    assert!(page.try_find("button \"Testing\"").is_err());
    page.find("button \"Gallery\"");
}

#[test]
fn tool_shortcuts_respect_rebindings_and_only_open_from_the_directory() {
    let mut page = home();
    let mut settings = Settings::default();
    settings
        .input
        .keyboard
        .insert("start_gallery".into(), Some("K".into()));
    settings
        .input
        .controller
        .insert("start_testing".into(), Some("west".into()));
    page.give_input(Input::Settings(settings));
    page.give_input(Input::Recordings(vec!["sample".to_owned()]));
    page.key(KeyCode::K);
    page.still();
    open_tools(&mut page);
    page.key(KeyCode::G);
    page.still();
    page.find("button \"Gallery\"");
    page.key(KeyCode::K);
    page.still();
    page.find("region \"gallery\"");
    page.press("button \"Back\"");
    page.still();
    page.pad(PadEvent::Down(PadButton::West));
    page.pad(PadEvent::Up(PadButton::West));
    page.still();
    page.find("region \"testing\"");
}

#[test]
fn uninstall_requires_confirmation_and_cancel_returns_to_about() {
    use app_client::command::Request;
    let mut page = home();
    page.press("button \"About\"");
    page.still();
    for cancel in [true, false] {
        page.press("button \"Uninstall\"");
        page.still();
        page.find("text \"Uninstall Vellum?\"");
        page.assert_focus("Cancel");
        assert!(!page.client_mut().quit_pending());
        if cancel {
            page.press("button \"Cancel\"");
        } else {
            page.nav(Nav::Cancel);
        }
        page.still();
        page.find("text \"Credits\"");
        assert!(!page.client_mut().quit_pending());
    }
    page.press("button \"Uninstall\"");
    page.still();
    page.press("button \"Uninstall\"");
    page.still();
    let exits: Vec<_> = std::iter::from_fn(|| page.next_request())
        .filter(|request| matches!(request, Request::Quit | Request::Uninstall))
        .collect();
    assert_eq!(exits, vec![Request::Uninstall]);
}

#[test]
fn about_opens_the_privacy_policy_and_stays_open() {
    let mut page = home();
    page.press("button \"About\"");
    page.still();
    page.press("button \"Privacy Policy\"");
    page.still();
    let opened: Vec<_> = std::iter::from_fn(|| page.next_request())
        .filter(|request| matches!(request, Request::OpenUrl(_)))
        .collect();
    assert_eq!(
        opened,
        [Request::OpenUrl(
            "https://www.playvellum.com/privacy.html".to_owned()
        )]
    );
    page.find("text \"Credits\"");
}

#[test]
fn about_omits_uninstall_on_an_older_host() {
    let mut page = home();
    page.client_mut().set_uninstall_available(false);
    page.press("button \"About\"");
    page.still();
    page.find("button \"Developer Tools\"");
    assert!(page.try_find("button \"Uninstall\"").is_err());
}

#[test]
fn compact_about_places_the_commit_directly_below_the_title_until_a_release_is_known() {
    let mut page = home();
    page.resize(Window {
        size: Size {
            width: 393.0,
            height: 852.0,
        },
        safe_area: Insets {
            top: 59.0,
            bottom: 34.0,
            ..Insets::default()
        },
        keyboard: 0.0,
        scale: 3.0,
        size_class: Some(super::COMPACT),
    });
    page.client_mut().set_build_commit("0acbdc52aeff");
    page.still();
    page.press("button \"About\"");
    page.still();

    let title = page.find("text \"Vellum\"").rect();
    let commit = page.find("text \"0acbdc5\"").rect();
    let commit_gap = commit.y - title.bottom();
    assert!(page.try_find("text \"v1\"").is_err());
    assert!((0.0..commit.height).contains(&commit_gap));

    page.give_input(Input::Version(1));
    page.still();
    let title = page.find("text \"Vellum\"").rect();
    let version = page.find("text \"v1\"").rect();
    let commit = page.find("text \"0acbdc5\"").rect();
    assert!(version.y >= title.bottom());
    assert!(commit.y >= version.bottom());
}

#[test]
fn compact_about_has_no_uninstall_action() {
    let mut page = home();
    page.resize(Window {
        size: Size {
            width: 390.0,
            height: 844.0,
        },
        safe_area: Insets::default(),
        keyboard: 0.0,
        scale: page.scale(),
        size_class: Some(super::COMPACT),
    });
    page.still();
    page.press("button \"About\"");
    page.still();
    page.find("button \"Developer Tools\"");
    assert!(page.try_find("button \"Uninstall\"").is_err());
}
