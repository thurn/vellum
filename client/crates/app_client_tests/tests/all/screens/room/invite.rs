use super::{INVITE, multiplayer, room};
use app_client::command::SessionCommand;
use app_client::driver::{OPEN, Page};
use app_client::{Failure, Input};
use kit_frame::frame::StateBits;
use kit_ui::input::Input as DeviceInput;
use vellum_protocol::ipc::{FixtureMessage, LIST_AGENTS};
use vellum_protocol::multiplayer::{LobbyOffer, RoomState};

fn paste(page: &mut Page, text: &str) {
    page.press("field \"invite\"");
    page.give_input(Input::Device(DeviceInput::Paste(text.to_owned())));
    page.still();
}

fn assert_invite(page: &mut Page, text: &str) {
    assert_eq!(page.field("invite").text, text);
    assert_eq!(
        page.find("button \"Join game\"")
            .states()
            .has(StateBits::DISABLED),
        text.is_empty()
    );
}

fn back(page: &mut Page) {
    page.press("region \"menu header\" > button \"close\"");
    page.still();
}

// The story checks the resulting frame's layout. These checks also observe the field
// value and whether the Join action is enabled, which generic layout checks cannot assert.
#[test]
fn returning_from_a_finished_room_clears_a_confirmed_invite() {
    let mut page = multiplayer();
    let code = INVITE.split_once('#').unwrap().1;
    paste(&mut page, code);
    page.press("button \"Join game\"");
    page.still();
    assert_invite(&mut page, code);

    page.give_input(Input::Room(room(1, true)));
    let mut finished = room(1, true);
    finished.state = RoomState::Over;
    page.give_input(Input::Room(finished));
    page.still();
    back(&mut page);
    assert_invite(&mut page, "");

    page.give_input(Input::Lobbies(vec![LobbyOffer {
        invite: INVITE.into(),
        host: "Sam".into(),
        format: "constructed".into(),
        open_seats: 1,
        seats: 2,
    }]));
    page.find("text \"Open games\"");
    page.find("region \"Open game 1\" > button \"Join\"");
}

#[test]
fn refused_invite_stays_editable_after_back() {
    let mut page = multiplayer();
    paste(&mut page, INVITE);
    page.press("button \"Join game\"");
    page.still();

    page.give_input(Input::Failure(Failure::RoomFull));
    page.still();
    page.find("text \"This game is full.\"");
    assert_invite(&mut page, INVITE);
    page.press("button \"Close\"");
    page.still();

    back(&mut page);
    page.press("button \"Multiplayer\"");
    page.still();
    assert_invite(&mut page, INVITE);
    page.press("field \"invite\"");
    page.chord("Cmd+A");
    page.give_input(Input::Device(DeviceInput::Paste("another code".into())));
    page.still();
    assert_invite(&mut page, "another code");
}

#[test]
fn rejoining_keeps_the_invite_in_the_join_field() {
    let mut page = super::page(vec![
        FixtureMessage::response(LIST_AGENTS, &super::super::agents()),
        FixtureMessage::Event {
            event: OPEN.to_owned(),
            payload: "start".into(),
        },
        FixtureMessage::response("rejoin_room", &()),
        FixtureMessage::response("leave_room", &()),
    ]);
    page.press("button \"Multiplayer\"");
    page.still();
    paste(&mut page, INVITE);
    page.give_input(Input::Multiplayer {
        rejoin: Some("Sam".into()),
        resumable: false,
    });
    page.still();
    page.press("button \"Rejoin Sam\"");
    page.give_input(Input::Room(room(1, true)));
    page.still();
    back(&mut page);
    assert_invite(&mut page, INVITE);
}

#[test]
fn joining_a_discovered_lobby_after_a_background_room_update_keeps_the_draft() {
    let mut page = multiplayer();
    paste(&mut page, "another code");
    page.press("button \"Host game\"");
    page.still();
    page.press("button \"Constructed\"");
    page.give_input(Input::Room(room(0, false)));
    page.still();
    back(&mut page);
    back(&mut page);
    page.give_input(Input::Room(room(0, true)));
    page.still();
    assert_invite(&mut page, "another code");
    page.take_commands();

    page.give_input(Input::Lobbies(vec![LobbyOffer {
        invite: INVITE.into(),
        host: "Sam".into(),
        format: "constructed".into(),
        open_seats: 1,
        seats: 2,
    }]));
    page.still();
    page.press("region \"Open game 1\" > button \"Join\"");
    page.still();
    assert_eq!(
        page.take_commands(),
        vec![
            SessionCommand::WatchLobbies(false),
            SessionCommand::Join {
                invite: INVITE.into(),
                name: String::new(),
            },
        ]
    );
    page.give_input(Input::Room(room(1, true)));
    page.still();
    back(&mut page);
    assert_invite(&mut page, "another code");
}
