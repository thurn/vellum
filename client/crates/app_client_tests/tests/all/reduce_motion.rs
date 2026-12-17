//! The Reduce Motion setting and the operating system's preference that the host sends: System
//! follows the host, On and Off ignore it, and the frame builders see the result.

use app_client::Input;
use app_client::settings::{ReduceMotion, Setting, Settings};
use app_screens::screens::settings::Message as SettingsMessage;
use kit_ui::element::Action;
use kit_ui::input::Input as DeviceInput;

use super::flat_layer::client;

#[test]
fn each_setting_with_each_host_preference_gives_the_expected_motion() {
    let cases = [
        (ReduceMotion::System, false, false),
        (ReduceMotion::System, true, true),
        (ReduceMotion::On, false, true),
        (ReduceMotion::On, true, true),
        (ReduceMotion::Off, false, false),
        (ReduceMotion::Off, true, false),
    ];
    for (setting, system, expected) in cases {
        // The saved settings arrive before the host's preference.
        let mut loaded = client();
        loaded.handle(Input::Settings(Settings {
            reduce_motion: setting,
            ..Settings::default()
        }));
        loaded.handle(Input::Device(DeviceInput::ReduceMotion(system)));
        let reduced = loaded.frame(1).reduced_motion();
        assert_eq!(reduced, expected, "{setting:?} with the system at {system}");

        // The host's preference arrives first, and the player then picks the setting.
        let mut picked = client();
        picked.handle(Input::Device(DeviceInput::ReduceMotion(system)));
        picked.dispatch(&Action::new(SettingsMessage::Change(
            Setting::ReduceMotion(setting),
        )));
        let reduced = picked.frame(1).reduced_motion();
        assert_eq!(
            reduced, expected,
            "{setting:?} picked with the system at {system}"
        );
    }
}

#[test]
fn a_change_of_the_system_preference_reaches_the_next_frame() {
    let mut client = client();
    assert!(!client.frame(1).reduced_motion());
    client.handle(Input::Device(DeviceInput::ReduceMotion(true)));
    assert!(client.frame(2).reduced_motion());
    client.handle(Input::Device(DeviceInput::ReduceMotion(false)));
    assert!(!client.frame(3).reduced_motion());
}

const MS: u64 = 1_000_000;

fn game_with_motion(reduced: bool) -> app_client::Client {
    let mut client = client();
    client.set_looking(true);
    client.handle(Input::Device(DeviceInput::ReduceMotion(reduced)));
    client.handle(super::flat_layer::deciding(super::flat_layer::prompt(
        "Pay {1}{U}",
    )));
    client.frame(0);
    client.frame(500 * MS);
    client
}

#[test]
fn settings_in_a_game_reaches_its_open_and_closed_state_at_once_with_reduced_motion() {
    use super::flat_layer::find;
    use kit_frame::frame::{Frame, Role};

    /// The panel of the open card, which is Settings' once it has opened.
    fn panel(frame: &Frame) -> &kit_frame::frame::Resolved {
        &frame.resolved[find(frame, Role::Region, "menu")]
    }

    for reduced in [false, true] {
        let mut client = game_with_motion(reduced);
        client.dispatch(&Action::new(SettingsMessage::Open));
        let opened = *panel(client.frame(501 * MS));
        let settled = *panel(client.frame(1_001 * MS));
        // The card, as on the main menu, has no entrance to cut.
        assert_eq!(opened.opacity.to_bits(), 1.0_f32.to_bits());
        assert_eq!(settled.opacity.to_bits(), 1.0_f32.to_bits());
        assert_eq!(opened.corners, settled.corners);

        // Settings close back to the game menu, which closes in turn.
        client.dispatch(&Action::new(SettingsMessage::Close));
        client.dispatch(&Action::new(
            app_screens::screens::game_menu::Message::Close,
        ));
        let closed = client.frame(1_002 * MS);
        assert!(
            !closed
                .resolved
                .iter()
                .any(|node| { closed.name(node.name) == "close" && node.interactive })
        );
        let frame = client.frame(1_502 * MS);
        assert!(
            !frame
                .resolved
                .iter()
                .any(|node| frame.name(node.name) == "menu")
        );
    }
}

#[test]
fn a_hovered_phase_control_reaches_its_final_opacity_at_once_with_reduced_motion() {
    use super::flat_layer::{centre, find, pointer};
    use kit_frame::frame::{Frame, Role, StateBits};
    use kit_ui::input::PointerPhase;

    const NAME: &str = "Your damage";
    let opacity = |frame: &Frame| frame.resolved[find(frame, Role::Icon, NAME)].opacity;

    for reduced in [false, true] {
        let mut client = game_with_motion(reduced);
        let frame = client.last_frame();
        let rest = opacity(frame);
        let at = centre(frame, find(frame, Role::Toggle, NAME));
        client.handle(pointer(PointerPhase::Move, at));

        let next = client.frame(501 * MS);
        let toggle = find(next, Role::Toggle, NAME);
        assert!(next.resolved[toggle].state.has(StateBits::HOVERED));
        assert_eq!(
            opacity(next).to_bits(),
            if reduced { 1.0 } else { rest }.to_bits()
        );
        assert_eq!(opacity(client.frame(751 * MS)).to_bits(), 1.0_f32.to_bits());

        client.handle(pointer(PointerPhase::Leave, at));
        assert_eq!(
            opacity(client.frame(752 * MS)).to_bits(),
            if reduced { rest } else { 1.0 }.to_bits()
        );
        assert_eq!(opacity(client.frame(1_002 * MS)).to_bits(), rest.to_bits());
    }
}

#[test]
fn refitting_the_table_camera_uses_the_new_projection_on_the_next_frame() {
    use kit_ui::input::{Insets, Size};

    for reduced in [false, true] {
        let mut client = game_with_motion(reduced);
        let before = client.last_frame().view_projection;
        client.handle(Input::Device(DeviceInput::Surface {
            size: Size {
                width: 393.0,
                height: 759.0,
            },
            scale: 1.0,
            safe_area: Insets::default(),
        }));
        let destination = client.table().camera().view_projection;
        assert_ne!(destination, before);
        assert_eq!(client.frame(501 * MS).view_projection, destination);
        assert_eq!(client.frame(1_001 * MS).view_projection, destination);
    }
}

#[test]
fn reducing_motion_mid_exchange_finishes_the_page_and_preserves_focus_and_press() {
    use app_client::driver::Duration;
    use kit_frame::frame::{StateBits, Wake};
    use kit_ui::input::{Nav, PadButton, PadEvent};

    let mut page = super::amethyst::home();
    // Single Player opens the format list, whose first button takes the focus.
    page.nav(Nav::Confirm);
    page.step(Duration::from_millis(80));
    page.give_input(Input::Device(DeviceInput::ReduceMotion(true)));
    assert!(page.try_find("button \"Single Player\"").is_err());
    page.find("button \"Constructed\"");
    assert!(!page.frame().ambient_motion);
    assert!(
        page.frame()
            .menu_faces
            .iter()
            .all(|face| face.ripple.is_none())
    );
    assert_eq!(page.client_mut().display_wake(), Wake::Never);
    let focused = page
        .frame()
        .menu_faces
        .iter()
        .find(|face| face.focus_visible)
        .unwrap()
        .clone();
    page.pad(PadEvent::Down(PadButton::South));
    let held = page
        .frame()
        .menu_faces
        .iter()
        .find(|face| face.state.has(StateBits::HELD))
        .unwrap();
    assert_eq!(held.id, focused.id);
    assert!(held.elevation < focused.elevation);
    page.pad(PadEvent::Disconnected);
    page.give_input(Input::Device(DeviceInput::ReduceMotion(false)));
    assert!(page.frame().ambient_motion);
    assert_eq!(page.client_mut().display_wake(), Wake::Now);
}

#[test]
fn reduced_motion_leaves_the_lit_hud_buttons_without_motes_or_glints() {
    use kit_ui::input::Tier;

    for reduced in [false, true] {
        let mut client = super::table_surfaces::paying(Tier::Enhanced);
        client.handle(Input::Device(DeviceInput::ReduceMotion(reduced)));
        let (mut motes, mut glints) = (0, 0);
        for step in 0..240_u64 {
            let frame = client.frame(600 * MS + step * 50 * MS);
            assert!(frame.menu_faces.iter().all(|face| face.bare));
            motes += super::table_surfaces::motes(frame).len();
            glints += frame
                .menu_faces
                .iter()
                .filter(|face| face.glint.is_some())
                .count();
        }
        assert_eq!(motes == 0 && glints == 0, reduced, "reduced: {reduced}");
    }
}

#[test]
fn settings_replaces_the_main_menu_at_once_with_reduced_motion() {
    use kit_ui::input::Nav;

    let mut page = super::amethyst::home();
    page.give_input(Input::Device(DeviceInput::ReduceMotion(true)));
    page.press("button \"Settings\"");
    assert!(page.try_find("button \"Single Player\"").is_err());
    let frame = page.frame();
    let close = frame
        .resolved
        .iter()
        .find(|node| frame.name(node.name) == "close")
        .unwrap();
    assert_eq!(close.opacity.to_bits(), 1.0_f32.to_bits());
    page.nav(Nav::Cancel);
    assert!(page.try_find("button \"close\"").is_err());
    let frame = page.frame();
    let back = frame
        .resolved
        .iter()
        .find(|node| frame.name(node.name) == "Single Player")
        .unwrap();
    assert_eq!(back.opacity.to_bits(), 1.0_f32.to_bits());
}
