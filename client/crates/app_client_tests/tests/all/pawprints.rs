//! The chooser of modes that cost pawprints sends each pick, and each pick taken back, from the
//! number keys and the pile. The interface checks see where its controls stand but not what a
//! press on them sends.

use app_client::Client;
use app_client::Input;
use app_client::command::SessionCommand;
use app_client::driver::Recording;
use game_probe::story::{Body, Story};
use glam::Vec2;
use kit_frame::frame::Role;
use kit_ui::input::Input as DeviceInput;
use kit_ui::input::{Key, KeyCode, KeyPhase, Modifiers, PointerPhase};
use vellum_protocol::prompt::{ButtonId, Click};

use super::flat_layer::{client, edges, find, pointer};

/// A millisecond, in the nanoseconds `Client::frame` takes.
const MS: u64 = 1_000_000;

/// A client at rest on the chooser of `story`.
fn choosing(story: &str) -> Client {
    let Body::Table(table) = Story::parse(story).expect("the story parses").body else {
        panic!("expected a table story");
    };
    let views = Recording(table.messages()).views().expect("its views");
    let mut client = client();
    client.handle(Input::Update(Box::new(
        views.last().expect("a view").clone(),
    )));
    for now in [0, MS, 5_000 * MS, 10_000 * MS] {
        client.frame(now);
    }
    while client.next_command().is_some() {}
    client
}

fn sent(client: &mut Client) -> Option<ButtonId> {
    match client.next_command()? {
        SessionCommand::Click(request) => match request.click {
            Click::Button { button } => Some(button),
            other => panic!("{other:?} is no press of a button"),
        },
        other => panic!("{other:?} is no click"),
    }
}

fn key(client: &mut Client, code: KeyCode) -> Option<ButtonId> {
    client.handle(Input::Device(DeviceInput::Key(Key {
        code,
        phase: KeyPhase::Down,
        modifiers: Modifiers::default(),
    })));
    sent(client)
}

/// Modes that cost one and two pawprints are picked, so two of the five are left.
const PART_SPENT: &str =
    include_str!("../../../game_hud/stories/prompts/pawprints-part-spent.story");
const FIVE: &str = include_str!("../../../game_hud/stories/prompts/pawprints-five.story");

#[test]
fn a_number_key_picks_the_mode_in_that_place_while_it_fits() {
    let pressed = |code| key(&mut choosing(PART_SPENT), code);
    assert_eq!(
        pressed(KeyCode::Digit2),
        Some(ButtonId::Option { index: 1 })
    );
    assert_eq!(pressed(KeyCode::Digit3), None, "it costs three pawprints");
    assert_eq!(pressed(KeyCode::Digit4), None, "there are three modes");
    assert_eq!(pressed(KeyCode::Space), Some(ButtonId::Confirm));
}

#[test]
fn a_press_on_the_edge_of_a_card_in_the_pile_takes_that_pick_back() {
    let label = "{P} — Each player sacrifices a creature of their choice.";
    for (story, picks) in [(PART_SPENT, 1), (FIVE, 5)] {
        for pick in 1..=picks {
            let mut client = choosing(story);
            let frame = client.frame(10_001 * MS);
            let card = find(frame, Role::Button, &format!("{label} ({pick})"));
            let (left, top, _, bottom) = edges(frame, card);
            let at = Vec2::new(left + 10.0, f32::midpoint(top, bottom));
            client.handle(pointer(PointerPhase::Down, at));
            client.handle(pointer(PointerPhase::Up, at));
            assert_eq!(sent(&mut client), Some(ButtonId::Unpick { index: 0 }));
        }
    }
}
