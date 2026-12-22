//! An update temporarily occupies a line in the card. About keeps the running
//! version visible after that message expires.

use app_client::command::Request;
use app_client::{Client, Input};
use glam::Vec2;
use kit_frame::frame::{AnchorBox, Role, Wake};
use kit_ui::input::Input as DeviceInput;
use kit_ui::input::{
    Button, Insets, Key, KeyCode, KeyPhase, Modifiers, Pointer, PointerKind, PointerPhase, Size,
};

use crate::swap::{SEC, client_on_start};

/// Whether the frame at `clock` draws an element named `name`.
fn shows(client: &mut Client, clock: u64, name: &str) -> bool {
    let frame = client.frame(clock);
    (frame.resolved.iter()).any(|element| frame.name(element.name) == name)
}

fn key(client: &mut Client, code: KeyCode, command: bool) {
    for phase in [KeyPhase::Down, KeyPhase::Up] {
        client.handle(Input::Device(DeviceInput::Key(Key {
            code,
            phase,
            modifiers: Modifiers {
                command,
                ..Modifiers::default()
            },
        })));
    }
}

#[test]
fn the_start_screen_says_updating_while_an_update_is_on_its_way_and_no_sheet_covers_it() {
    let mut client = client_on_start();
    assert!(!shows(&mut client, 0, "Updating"));

    client.handle(Input::Updating(true));
    assert!(shows(&mut client, SEC, "Updating"));
    assert!(shows(&mut client, SEC, "update notice"));
    // The spinner turns, so the display paints the next frame at once, but nothing waits on it.
    assert_eq!(client.display_wake(), Wake::Now);
    assert_ne!(client.wake(), Wake::Now);

    key(&mut client, KeyCode::B, true);
    assert!(client.sheet_open());
    // The report's first two frames are the picture it saves: the frame on screen at the
    // press, notice included. The frames after them draw the report over the screen.
    for tick in 1..=2 {
        assert!(
            shows(&mut client, 2 * SEC - 3 + tick, "Updating"),
            "picture frame {tick}"
        );
    }
    assert!(!shows(&mut client, 2 * SEC, "Updating"));
    key(&mut client, KeyCode::Escape, false);
    assert!(shows(&mut client, 3 * SEC, "Updating"));

    client.handle(Input::Updating(false));
    assert!(!shows(&mut client, 4 * SEC, "update notice"));
}

#[test]
fn the_start_screen_says_which_version_it_updated_to_for_ten_seconds() {
    let mut client = client_on_start();
    client.handle(Input::Updated(412));
    assert!(shows(&mut client, SEC, "Updated to v412"));
    assert_eq!(client.wake(), Wake::At(11 * SEC));
    assert!(shows(&mut client, 11 * SEC - 1, "Updated to v412"));
    // Home loses the update line once the message expires.
    assert!(!shows(&mut client, 11 * SEC, "Updated to v412"));
    assert!(!shows(&mut client, 20 * SEC, "v412"));
}

#[test]
fn about_shows_the_running_version_even_while_an_update_is_downloading() {
    let mut client = client_on_start();
    assert!(!shows(&mut client, 0, "update notice"));
    client.handle(Input::Version(5));
    assert!(!shows(&mut client, SEC, "v5"));
    client.apply_handoff(&serde_json::json!({"screen":"start","menu":{"route":"about"}}));
    assert!(shows(&mut client, SEC, "v5"));

    client.handle(Input::Updating(true));
    assert!(shows(&mut client, 2 * SEC, "Updating"));
    assert!(shows(&mut client, 2 * SEC, "v5"));
    client.handle(Input::Updating(false));
    assert!(shows(&mut client, 3 * SEC, "v5"));

    client.handle(Input::Updated(6));
    assert!(shows(&mut client, 4 * SEC, "Updated to v6"));
    assert!(shows(&mut client, 14 * SEC, "v6"));

    // A bug report goes straight to the region chooser over the page the player was on, so the
    // About page keeps showing the running version under it.
    key(&mut client, KeyCode::B, true);
    assert!(shows(&mut client, 15 * SEC, "v6"));
    client.frame(16 * SEC);
    assert!(shows(&mut client, 17 * SEC, "v6"));
}

#[test]
fn the_main_menu_shows_an_update_available_link_that_opens_its_url() {
    let mut client = client_on_start();
    client.handle(Input::Device(DeviceInput::Platform {
        mac: false,
        handheld: true,
    }));
    client.handle(Input::Device(DeviceInput::Surface {
        size: Size {
            width: 393.0,
            height: 852.0,
        },
        scale: 3.0,
        safe_area: Insets {
            top: 59.0,
            bottom: 34.0,
            ..Insets::default()
        },
    }));
    let url = "altstore-classic://install?url=https://releases.playvellum.com/Vellum-123.ipa";
    client.handle(Input::UpdateAvailable(Some(url.to_owned())));
    let frame = client.frame(SEC);
    let link = frame
        .resolved
        .iter()
        .find(|element| {
            element.role == Role::Button && frame.name(element.name) == "Update available"
        })
        .expect("Update available link is shown on the main menu");
    let bounds = AnchorBox::around(link.corners).rect();
    assert!(
        bounds.width >= 40.0 && bounds.height >= 40.0,
        "link target should meet phone touch size: {bounds:?}"
    );
    let position = bounds.centre();
    // The menu can request music as it opens. Opening the installer requires a tap.
    while let Some(request) = client.next_request() {
        assert!(
            !matches!(request, Request::OpenUrl(_)),
            "the update link opened before the tap: {request:?}"
        );
    }
    for phase in [PointerPhase::Down, PointerPhase::Up] {
        client.handle(Input::Device(DeviceInput::Pointer(Pointer {
            id: 1,
            kind: PointerKind::Touch,
            phase,
            position,
            button: Button::Primary,
            wheel: Vec2::ZERO,
            modifiers: Modifiers::default(),
        })));
    }
    client.frame(2 * SEC);
    let requests: Vec<_> = std::iter::from_fn(|| client.next_request()).collect();
    assert_eq!(requests, vec![Request::OpenUrl(url.to_owned())]);

    // Apply menu changes without fading out the outgoing page.
    client.handle(Input::Device(DeviceInput::ReduceMotion(true)));
    client.apply_handoff(&serde_json::json!({"screen":"start","menu":{"route":"about"}}));
    assert!(!shows(&mut client, 3 * SEC, "Update available"));

    // Returning to Home shows it again, and clearing removes it.
    client.apply_handoff(&serde_json::json!({"screen":"start","menu":{"route":"home"}}));
    assert!(shows(&mut client, 4 * SEC, "Update available"));
    client.handle(Input::UpdateAvailable(None));
    assert!(!shows(&mut client, 5 * SEC, "Update available"));
}
