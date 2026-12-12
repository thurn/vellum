//! A player's captured Doomsday search ("Choose Cards", with "Your Library" and "Your Graveyard"
//! zone tabs) and clicks on the table's piles while it is up. A click on the graveyard pile
//! used to open the pile viewer under the search's fan, which covered its close button and hid
//! the prompt's title, tabs and Done, so the player could not get back to the search.
//!
//! The story's generic checks cover a click on a pile without a tab. This test also reads the
//! command the click sends, which no frame check can see: the graveyard pile must press the
//! "Your Graveyard" tab, so that the search shows the graveyard in its fan.

use app_client::command::SessionCommand;
use app_client::driver::Recording;
use app_client::{Client, Config, Input};
use game_probe::story::{Body, Story};
use kit_frame::frame::{Frame, Role};
use kit_ui::input::{Input as DeviceInput, Insets, PointerPhase, Tier};
use vellum_protocol::prompt::{ButtonId, Click};
use vellum_protocol::protocol::{Side, ZoneName};

use super::flat_layer::{centre, fill_glyphs, find, pointer};

const TICK: u64 = 8_333_333;

/// The captured search at rest, with the commands sent while it settled read away.
fn captured_search() -> (Client, u64) {
    let story = Story::parse(include_str!(
        "../../../game_table/stories/search-graveyard-pile-click.story"
    ))
    .expect("the Doomsday capture parses");
    let Body::Capture { capture, .. } = story.body else {
        panic!("the Doomsday story is a capture");
    };
    let mut client = Client::new(crate::test_data::data(), Config::LARGEST);
    client.set_looking(true);
    client.handle(Input::Device(DeviceInput::Surface {
        size: story.header.window,
        scale: capture.scale,
        safe_area: Insets::default(),
    }));
    client.handle(Input::Device(DeviceInput::Tier(Tier::Enhanced)));
    for update in Recording(capture.messages).views().unwrap() {
        client.handle(Input::Update(Box::new(update)));
    }
    client.frame(0);
    fill_glyphs(&mut client);
    let mut now = 0;
    for _ in 0..600 {
        now += TICK;
        client.frame(now);
    }
    while client.next_command().is_some() {}
    (client, now)
}

fn named(frame: &Frame, role: Role, name: &str) -> bool {
    (frame.resolved.iter()).any(|element| element.role == role && frame.name(element.name) == name)
}

/// Clicks the pile named `pile` and returns the clicks sent, checking that the search is
/// still whole after the click and that no pile viewer opened.
fn click_pile(pile: &str) -> Vec<Click> {
    let (mut client, now) = captured_search();
    let frame = client.frame(now + TICK);
    let at = centre(frame, find(frame, Role::Pile, pile));
    client.handle(pointer(PointerPhase::Down, at));
    client.handle(pointer(PointerPhase::Up, at));
    let clicks = std::iter::from_fn(|| client.next_command())
        .map(|command| match command {
            SessionCommand::Click(request) => request.click,
            other => panic!("a pile click sends only a click, not {other:?}"),
        })
        .collect();
    let frame = client.frame(now + 30 * TICK);
    assert!(
        !named(frame, Role::Region, "viewer"),
        "{pile}: no pile viewer opens over the search"
    );
    for (role, name) in [
        (Role::Text, "Choose Cards"),
        (Role::Button, "Your Library"),
        (Role::Button, "Your Graveyard"),
        (Role::Button, "Done"),
    ] {
        assert!(
            named(frame, role, name),
            "{pile}: the search keeps its {name:?}"
        );
    }
    clicks
}

#[test]
fn graveyard_pile_presses_the_searchs_graveyard_tab() {
    assert_eq!(
        click_pile("Your graveyard"),
        [Click::Button {
            button: ButtonId::ShowZone {
                player: Side::YOU,
                zone: ZoneName::Graveyard,
            },
        }]
    );
}

#[test]
fn piles_without_a_tab_do_nothing_during_the_search() {
    for pile in ["Opponent's graveyard", "Opponent's library"] {
        assert_eq!(click_pile(pile), [], "{pile} sends nothing");
    }
}
