//! Hover tooltip on the top-right bug report button and the one-time purple callout shown when
//! a new player idles at the start of their first main phase.

use app_client::command::Request;
use app_client::settings::Settings;
use app_client::{BUG_HINT_IDLE_NS, BUG_HINT_NAME, BUG_HINT_SHOW_NS, Client, Input};
use glam::Vec2;
use kit_frame::frame::{Role, Wake};
use kit_ui::input::{
    Button, Input as DeviceInput, Insets, Modifiers, Pointer, PointerKind, PointerPhase, Size,
};
use vellum_protocol::protocol::{Side, Step};

use super::flat_layer::{centre, client as make_client, deciding, find, prompt};
use super::hud::{has, tooltip_words};
use super::touch::client_in;

const MS: u64 = 1_000_000;

fn first_main_update() -> vellum_protocol::GameUpdate {
    let Input::Update(mut update) = deciding(prompt("Pass")) else {
        unreachable!("a decision is sent in a game update");
    };
    update.view.turn.number = 1;
    update.view.turn.own_number = 1;
    update.view.turn.active = Side::YOU;
    update.view.turn.step = Step::PrecombatMain;
    *update
}

fn regular_client(mac: bool, settings: Settings) -> Client {
    let mut client = make_client();
    client.handle(Input::Device(DeviceInput::Platform {
        mac,
        handheld: false,
    }));
    client.handle(Input::Settings(settings));
    client.handle(Input::Update(Box::new(first_main_update())));
    client.set_looking(true);
    // Settle the initial game view before the idle clock begins.
    client.frame(0);
    client
}

fn mouse(phase: PointerPhase, position: Vec2) -> Input {
    Input::Device(DeviceInput::Pointer(Pointer {
        id: 0,
        kind: PointerKind::Mouse,
        phase,
        position,
        button: Button::Primary,
        wheel: Vec2::ZERO,
        modifiers: Modifiers::default(),
    }))
}

fn move_mouse(client: &mut Client, at: Vec2) {
    client.handle(mouse(PointerPhase::Move, at));
}

fn click_mouse(client: &mut Client, at: Vec2) {
    client.handle(mouse(PointerPhase::Down, at));
    client.handle(mouse(PointerPhase::Up, at));
}

fn saved_bug_hint_seen(client: &mut Client) -> bool {
    let mut seen = false;
    while let Some(request) = client.next_request() {
        if let Request::SaveSettings(settings) = request {
            seen |= settings.bug_hint_seen;
        }
    }
    seen
}

#[test]
fn bug_button_hover_tooltip_shows_platform_and_rebound_shortcut() {
    let seen = Settings {
        bug_hint_seen: true,
        ..Settings::default()
    };

    // macOS default: Cmd+B.
    let mut mac = regular_client(true, seen.clone());
    let (bug_center, bug_left) = {
        let frame = mac.frame(MS);
        let bug = find(frame, Role::Button, "Report bug");
        (centre(frame, bug), frame.resolved[bug].corners[0].x)
    };
    move_mouse(&mut mac, bug_center);
    let frame = mac.frame(2 * MS);
    let tip = find(frame, Role::Text, "tooltip Report bug");
    assert_eq!(tooltip_words(frame, tip), "Report a bug (Cmd+B)");
    // Placed to the left of the bug button so it never covers Gear or Undo.
    let tip_right = frame.resolved[tip].corners[1].x;
    assert!(
        tip_right < bug_left,
        "hover tip right {tip_right} should sit left of bug button left {bug_left}"
    );

    // Non-Mac default: Ctrl+B.
    let mut win = regular_client(false, seen.clone());
    let frame = win.frame(MS);
    let bug = centre(frame, find(frame, Role::Button, "Report bug"));
    move_mouse(&mut win, bug);
    let frame = win.frame(2 * MS);
    let tip = find(frame, Role::Text, "tooltip Report bug");
    assert_eq!(tooltip_words(frame, tip), "Report a bug (Ctrl+B)");

    // Unbound keyboard shortcut falls back cleanly to "Report a bug".
    let mut unbound = seen;
    unbound.input.keyboard.insert("bug_report".to_owned(), None);
    let mut client = regular_client(false, unbound);
    let frame = client.frame(MS);
    let bug = centre(frame, find(frame, Role::Button, "Report bug"));
    move_mouse(&mut client, bug);
    let frame = client.frame(2 * MS);
    let tip = find(frame, Role::Text, "tooltip Report bug");
    assert_eq!(tooltip_words(frame, tip), "Report a bug");
}

#[test]
fn corner_bug_hint_appears_after_idle_and_auto_dismisses() {
    let mut client = regular_client(true, Settings::default());
    let start = 100 * MS;

    // First frame starts the 5 s idle clock; not yet shown.
    let frame = client.frame(start);
    assert!(!has(frame, Role::Region, BUG_HINT_NAME));
    assert_eq!(client.display_wake(), Wake::At(start + BUG_HINT_IDLE_NS));

    // Still hidden just before 5 s.
    let frame = client.frame(start + BUG_HINT_IDLE_NS - MS);
    assert!(!has(frame, Role::Region, BUG_HINT_NAME));
    assert!(!saved_bug_hint_seen(&mut client));

    // At 5 s, the purple callout appears to the left of the bug icon and persists bug_hint_seen.
    let shown_at = start + BUG_HINT_IDLE_NS;
    let bug_center = {
        let frame = client.frame(shown_at);
        let hint = find(frame, Role::Region, BUG_HINT_NAME);
        let bug = find(frame, Role::Button, "Report bug");
        assert!(
            frame.resolved[hint].corners[1].x < frame.resolved[bug].corners[0].x,
            "desktop callout should stand to the left of the bug icon"
        );
        assert!(has(
            frame,
            Role::Text,
            "Something not working? Report a bug!"
        ));
        centre(frame, bug)
    };
    assert!(saved_bug_hint_seen(&mut client));
    assert_eq!(client.display_wake(), Wake::At(shown_at + BUG_HINT_SHOW_NS));

    // While the callout is up, hovering the bug button suppresses the hover tooltip.
    move_mouse(&mut client, bug_center);
    let frame = client.frame(shown_at + 10 * MS);
    assert!(!has(frame, Role::Text, "tooltip Report bug"));

    // Auto-dismisses at 10 s after appearing.
    let frame = client.frame(shown_at + BUG_HINT_SHOW_NS);
    assert!(!has(frame, Role::Region, BUG_HINT_NAME));
}

#[test]
fn bug_hint_dismisses_on_click_and_never_reappears() {
    let mut client = regular_client(true, Settings::default());
    let start = 100 * MS;
    client.frame(start);
    let frame = client.frame(start + BUG_HINT_IDLE_NS);
    let hint = centre(frame, find(frame, Role::Region, BUG_HINT_NAME));

    click_mouse(&mut client, hint);
    let frame = client.frame(start + BUG_HINT_IDLE_NS + MS);
    assert!(!has(frame, Role::Region, BUG_HINT_NAME));

    // Never shows again later even after another idle interval.
    let frame = client.frame(start + 3 * BUG_HINT_IDLE_NS);
    assert!(!has(frame, Role::Region, BUG_HINT_NAME));
}

#[test]
fn bug_hint_dismisses_on_game_action_and_bug_report_open() {
    // 1. Taking a game action while the callout is showing dismisses it.
    let mut client = regular_client(false, Settings::default());
    let start = 100 * MS;
    client.frame(start);
    let frame = client.frame(start + BUG_HINT_IDLE_NS);
    assert!(has(frame, Role::Region, BUG_HINT_NAME));

    let action_btn = centre(frame, find(frame, Role::Button, "Auto Pay"));
    click_mouse(&mut client, action_btn);
    let frame = client.frame(start + BUG_HINT_IDLE_NS + MS);
    assert!(!has(frame, Role::Region, BUG_HINT_NAME));

    // 2. Opening the bug report before the 5 s wait ends marks bug_hint_seen so it never shows.
    let mut early = regular_client(false, Settings::default());
    let frame = early.frame(start);
    let bug = centre(frame, find(frame, Role::Button, "Report bug"));
    click_mouse(&mut early, bug);
    early.frame(start + MS);
    assert!(saved_bug_hint_seen(&mut early));
}

#[test]
fn mobile_bug_hint_describes_two_finger_double_tap() {
    let mut client = client_in(
        first_main_update(),
        Size {
            width: 393.0,
            height: 852.0,
        },
        Insets::default(),
    );
    client.set_looking(true);
    let start = 100 * MS;
    let frame = client.frame(start);
    assert!(!has(frame, Role::Region, BUG_HINT_NAME));

    let frame = client.frame(start + BUG_HINT_IDLE_NS);
    assert!(has(frame, Role::Region, BUG_HINT_NAME));
    assert!(has(
        frame,
        Role::Text,
        "Something not working? Double-tap with two fingers to report a bug!"
    ));
}
