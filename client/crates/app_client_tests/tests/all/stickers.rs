//! The chooser of a sticker: Back takes back the choice of the object with the session's undo, and
//! a sticker that is used or costs too many tickets can't be pressed. The interface checks see where
//! its buttons stand but not what a press on them sends.

use app_client::Client;
use app_client::Input;
use app_client::command::SessionCommand;
use app_client::driver::Recording;
use game_probe::story::{Body, Story};
use glam::Vec2;
use kit_frame::frame::Role;
use kit_ui::input::PointerPhase;
use vellum_protocol::prompt::{ButtonId, Click};

use super::flat_layer::{client, edges, find, pointer};

/// A millisecond, in the nanoseconds `Client::frame` takes.
const MS: u64 = 1_000_000;
const STORY: &str = include_str!("../../../game_hud/stories/prompts/sticker-used.story");

fn choosing() -> Client {
    let Body::Table(table) = Story::parse(STORY).expect("the story parses").body else {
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

/// What a press on the button named `name` sends.
fn press(name: &str) -> Option<SessionCommand> {
    let mut client = choosing();
    let frame = client.frame(10_001 * MS);
    let button = find(frame, Role::Button, name);
    let (left, top, right, bottom) = edges(frame, button);
    let at = Vec2::new(f32::midpoint(left, right), f32::midpoint(top, bottom));
    client.handle(pointer(PointerPhase::Down, at));
    client.handle(pointer(PointerPhase::Up, at));
    client.next_command()
}

fn pressed(name: &str) -> Option<ButtonId> {
    match press(name)? {
        SessionCommand::Click(request) => match request.click {
            Click::Button { button } => Some(button),
            other => panic!("{other:?} is no press of a button"),
        },
        other => panic!("{other:?} is no click"),
    }
}

#[test]
fn back_undoes_the_choice_of_the_object() {
    assert!(matches!(press("Back"), Some(SessionCommand::Undo(_))));
}

#[test]
fn only_an_unused_sticker_that_the_tickets_pay_for_can_be_pressed() {
    assert_eq!(pressed("Done"), Some(ButtonId::Confirm));
    assert_eq!(pressed("“Guacamole”"), Some(ButtonId::Option { index: 2 }));
    assert_eq!(pressed("Art 1 · Used"), None);
    assert_eq!(pressed("5/3 (3 tickets)"), None);
}
