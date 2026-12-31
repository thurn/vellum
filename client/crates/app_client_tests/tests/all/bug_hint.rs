//! Hover tooltip on the top-right bug report button and the one-time purple callout shown the
//! first time a player reaches one of their own main phases.

use app_client::command::Request;
use app_client::settings::Settings;
use app_client::{BUG_HINT_NAME, BUG_HINT_SHOW_NS, Client, Input};
use glam::Vec2;
use kit_frame::frame::{Role, Wake};
use kit_ui::input::{
    Button, Input as DeviceInput, Insets, Key, KeyCode, KeyPhase, Modifiers, Pointer, PointerKind,
    PointerPhase, Size,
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
    // Settle the initial game view, which the callout waits for.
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

/// Draws frames only when the client asks for one, as a host does, until the callout shows.
fn frame_until_hint(client: &mut Client, mut now: u64) -> u64 {
    for _ in 0..2_000 {
        if has(client.frame(now), Role::Region, BUG_HINT_NAME) {
            return now;
        }
        now = match client.display_wake() {
            Wake::Now => now + 16 * MS,
            Wake::At(at) => at.max(now + MS),
            Wake::Never => panic!("the client went to sleep without showing the callout"),
        };
    }
    panic!("the callout never showed");
}

#[test]
fn corner_bug_hint_appears_at_once_and_auto_dismisses() {
    let mut client = regular_client(true, Settings::default());
    let shown_at = frame_until_hint(&mut client, MS);
    assert!(shown_at < 1_000 * MS, "the callout waited until {shown_at}");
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

    // While the callout is up, hovering the bug button suppresses the hover tooltip.
    move_mouse(&mut client, bug_center);
    let frame = client.frame(shown_at + 10 * MS);
    assert!(!has(frame, Role::Text, "tooltip Report bug"));

    let frame = client.frame(shown_at + BUG_HINT_SHOW_NS - MS);
    assert!(has(frame, Role::Region, BUG_HINT_NAME));
    let frame = client.frame(shown_at + BUG_HINT_SHOW_NS);
    assert!(!has(frame, Role::Region, BUG_HINT_NAME));
}

/// Every game starts with the opening hand, so answering that prompt must not use up the
/// callout.
#[test]
fn bug_hint_shows_after_the_opening_hand_is_kept() {
    let main_phase = first_main_update();
    let mut opening = main_phase.clone();
    opening.view.turn.number = 0;
    opening.view.turn.own_number = 0;

    let mut client = make_client();
    client.handle(Input::Settings(Settings::default()));
    client.handle(Input::Update(Box::new(opening)));
    client.set_looking(true);
    client.frame(0);
    let frame = client.frame(MS);
    assert!(!has(frame, Role::Region, BUG_HINT_NAME));
    let answer = centre(frame, find(frame, Role::Button, "Auto Pay"));
    click_mouse(&mut client, answer);
    assert!(client.next_command().is_some(), "the prompt was answered");

    client.handle(Input::Update(Box::new(main_phase)));
    frame_until_hint(&mut client, 2 * MS);
}

#[test]
fn bug_hint_shows_in_a_later_turns_main_phase_but_not_the_opponents() {
    let mut theirs = first_main_update();
    theirs.view.turn.number = 4;
    theirs.view.turn.active = Side::OPPONENT;
    let mut yours = first_main_update();
    yours.view.turn.number = 5;
    yours.view.turn.own_number = 3;

    let mut client = make_client();
    client.handle(Input::Settings(Settings::default()));
    client.handle(Input::Update(Box::new(theirs)));
    client.set_looking(true);
    client.frame(0);
    assert!(!has(client.frame(MS), Role::Region, BUG_HINT_NAME));
    client.handle(Input::Update(Box::new(yours)));
    frame_until_hint(&mut client, 2 * MS);
}

#[test]
fn bug_hint_waits_for_saved_settings_and_shows_only_once() {
    let mut client = make_client();
    client.handle(Input::Update(Box::new(first_main_update())));
    client.set_looking(true);
    client.frame(0);
    assert!(!has(client.frame(MS), Role::Region, BUG_HINT_NAME));

    client.handle(Input::Settings(Settings {
        bug_hint_seen: true,
        ..Settings::default()
    }));
    client.frame(2 * MS);
    assert!(!has(client.frame(3 * MS), Role::Region, BUG_HINT_NAME));
}

#[test]
fn bug_hint_dismisses_on_click_and_never_reappears() {
    let mut client = regular_client(true, Settings::default());
    let shown_at = frame_until_hint(&mut client, MS);
    let frame = client.frame(shown_at + 500 * MS);
    let hint = centre(frame, find(frame, Role::Region, BUG_HINT_NAME));

    click_mouse(&mut client, hint);
    for later in [501, 1_000, 30_000] {
        let frame = client.frame(shown_at + later * MS);
        assert!(!has(frame, Role::Region, BUG_HINT_NAME));
    }
}

#[test]
fn bug_hint_outlasts_a_game_action_and_closes_for_the_bug_report() {
    let mut client = regular_client(false, Settings::default());
    let shown_at = frame_until_hint(&mut client, MS);

    let frame = client.frame(shown_at + MS);
    let action = centre(frame, find(frame, Role::Button, "Auto Pay"));
    click_mouse(&mut client, action);
    assert!(client.next_command().is_some(), "the prompt was answered");
    let frame = client.frame(shown_at + 2 * MS);
    assert!(has(frame, Role::Region, BUG_HINT_NAME));

    let bug = centre(frame, find(frame, Role::Button, "Report bug"));
    click_mouse(&mut client, bug);
    // The report first holds the frame that was on screen, callout included, for its picture.
    let mut now = shown_at + 3 * MS;
    while has(client.frame(now), Role::Region, BUG_HINT_NAME) {
        now += 16 * MS;
        assert!(
            now < shown_at + 1_000 * MS,
            "the callout stayed over the report"
        );
    }

    // Closing the report does not bring the callout back.
    for phase in [KeyPhase::Down, KeyPhase::Up] {
        client.handle(Input::Device(DeviceInput::Key(Key {
            code: KeyCode::Escape,
            phase,
            modifiers: Modifiers::default(),
        })));
    }
    let frame = client.frame(now + 500 * MS);
    assert!(has(frame, Role::Button, "Report bug"));
    assert!(!has(frame, Role::Region, BUG_HINT_NAME));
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
    client.handle(Input::Settings(Settings::default()));
    client.set_looking(true);
    let shown_at = frame_until_hint(&mut client, MS);
    assert!(has(
        client.frame(shown_at),
        Role::Text,
        "Something not working? Double-tap with two fingers to report a bug!"
    ));
}
