//! The bug report's touch gesture, a double tap with two fingers, opens the report on every
//! screen and sheet and in every state of a game, as a person's fingers make it: spread apart,
//! landing and lifting a little out of step, and in either order.

use app_client::Client;
use app_screens::screens::{game_menu, start};
use game_hud::navigation::Screen;
use glam::Vec2;
use kit_frame::frame::Frame;
use kit_ui::element::Action;
use kit_ui::input::{Input as DeviceInput, Insets, PointerPhase};
use vellum_protocol::protocol::{LossReason, OutcomeView, Side, Status, ZoneName};
use vellum_protocol::testing::{ScriptBuilder, ViewBuilder};

use super::flat_layer;
use super::screens_compact::opening_update;
use super::touch::{clicks, client_in, felt, finger, on, paying, reports, tap};

/// A millisecond, in the nanoseconds `Client::frame` takes.
const MS: u64 = 1_000_000;

const WINDOW: kit_ui::input::Size = kit_ui::input::Size {
    width: 1600.0,
    height: 900.0,
};

/// One tap of two fingers, `first` landing at `now` and `second` `lag` ms later, both lifting
/// 120 ms after `now`. Frames are drawn between the touches, as a host draws them.
fn tap_two(client: &mut Client, now: u64, first: (u8, Vec2), second: (u8, Vec2), lag: u64) {
    client.frame(now * MS);
    client.handle(finger(first.0, PointerPhase::Down, first.1));
    client.frame((now + lag) * MS);
    client.handle(finger(second.0, PointerPhase::Down, second.1));
    client.frame((now + 100) * MS);
    client.handle(finger(first.0, PointerPhase::Up, first.1));
    client.frame((now + 120) * MS);
    client.handle(finger(second.0, PointerPhase::Up, second.1));
}

/// A two-finger double tap at `at` starting at `now`: the fingers 70 points apart, the second
/// landing `lag` ms after the first, and the other finger first on the second tap.
fn double_tap_two(client: &mut Client, now: u64, at: Vec2, lag: u64) {
    let left = (1, at);
    let right = (2, at + Vec2::new(70.0, 8.0));
    tap_two(client, now, left, right, lag);
    tap_two(client, now + 280, right, left, lag);
    client.frame((now + 420) * MS);
    client.frame((now + 440) * MS);
}

/// The middle of the window and points around it, where the fingers land in turn.
fn places() -> [Vec2; 5] {
    let (w, h) = (WINDOW.width, WINDOW.height);
    [
        Vec2::new(w * 0.5, h * 0.5),
        Vec2::new(w * 0.25, h * 0.3),
        Vec2::new(w * 0.6, h * 0.8),
        Vec2::new(w * 0.2, h * 0.9),
        Vec2::new(w * 0.7, h * 0.15),
    ]
}

/// A client on the start screen.
fn start_screen() -> Client {
    let mut client = flat_layer::client();
    client.dispatch(&Action::new(start::Message::Open(Screen::Start)));
    client.frame(MS);
    client
}

fn screen(screen: Screen) -> Client {
    let mut client = start_screen();
    client.dispatch(&Action::new(start::Message::Open(screen)));
    client.frame(2 * MS);
    client
}

fn game_menu_open() -> Client {
    let mut client = paying();
    client.dispatch(&Action::new(game_menu::Message::Open));
    client.frame(2 * MS);
    client
}

fn settings_in_game() -> Client {
    let mut client = game_menu_open();
    client.dispatch(&Action::new(game_menu::Message::Settings));
    client.frame(3 * MS);
    client
}

/// The sample table with a card shown whole after a one-finger tap on it.
fn inspecting() -> Client {
    let mut client = paying();
    let frame = client.frame(2 * MS).clone();
    tap(&mut client, 1, on(&frame, "Serra Angel"));
    client.frame(3 * MS);
    client
}

fn opening() -> Client {
    let mut client = client_in(opening_update(), WINDOW, Insets::default());
    client.frame(2 * MS);
    client
}

fn game_over() -> Client {
    let mut builder = ViewBuilder::new();
    builder.card(ZoneName::Battlefield, Side::YOU, "Jace, the Mind Sculptor");
    builder.script(ScriptBuilder::reset().build());
    let mut update = builder.update();
    update.view.status = Status::Over {
        outcome: OutcomeView::Win {
            winner: Side::YOU,
            reason: LossReason::Life,
            by: None,
            with: Vec::new(),
        },
    };
    let mut client = client_in(update, WINDOW, Insets::default());
    client.frame(2 * MS);
    client
}

fn console_open() -> Client {
    let mut client = paying();
    client.handle(app_client::Input::Device(DeviceInput::OpenConsole));
    client.frame(2 * MS);
    client
}

type State = (&'static str, fn() -> Client);

const STATES: [State; 11] = [
    ("the start screen", start_screen),
    ("the gallery", || screen(Screen::Gallery)),
    ("the testing screen", || screen(Screen::Testing)),
    ("a game with a prompt", paying),
    ("the game menu", game_menu_open),
    ("the settings over a game", settings_in_game),
    ("a card shown whole", inspecting),
    ("the opening hand", opening),
    ("the game result", game_over),
    ("the debug console over a game", console_open),
    ("the start screen at 1 s", || {
        let mut client = start_screen();
        client.frame(1000 * MS);
        client
    }),
];

#[test]
fn a_two_finger_double_tap_opens_the_report_on_every_screen_and_state() {
    let mut missed = Vec::new();
    for (name, state) in STATES {
        for (place, at) in places().into_iter().enumerate() {
            // At 20 ms the screen is still coming in; by 10 s it is at rest.
            for (start, lag) in [(20, 0), (20, 110), (10_000, 0), (10_000, 30), (10_000, 110)] {
                let mut client = state();
                reports(&mut client);
                double_tap_two(&mut client, start, at, lag);
                let opened = reports(&mut client);
                if opened != 1 {
                    missed.push(format!(
                        "{name}, place {place}, at {start} ms, lag {lag} ms: {opened}"
                    ));
                }
            }
        }
    }
    assert!(missed.is_empty(), "missed:\n{}", missed.join("\n"));
}

#[test]
fn a_two_finger_double_tap_in_a_game_plays_nothing() {
    let places: [fn(&Frame) -> Vec2; 2] = [|frame| on(frame, "Counterspell"), felt];
    for place in places {
        let mut client = paying();
        let frame = client.frame(2 * MS).clone();
        reports(&mut client);
        clicks(&mut client);
        let at = place(&frame);
        double_tap_two(&mut client, 10_000, at, 30);
        assert_eq!(reports(&mut client), 1, "at {at}");
        assert_eq!(clicks(&mut client), Vec::new(), "at {at}");
    }
}
