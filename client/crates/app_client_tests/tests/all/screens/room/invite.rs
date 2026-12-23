use super::{INVITE, multiplayer, room};
use app_client::command::SessionCommand;
use app_client::driver::{OPEN, Page};
use app_client::{Failure, Input, JoinFailure, JoinState};
use app_screens::screens::start::Continuable;
use kit_frame::frame::StateBits;
use kit_ui::input::{Input as DeviceInput, KeyCode};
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
    assert_eq!(page.field("invite").text, code);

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
    assert_disabled(&mut page, "button \"Connecting…\"", true);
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

fn assert_disabled(page: &mut Page, button: &str, disabled: bool) {
    let states = page.find(button).states();
    assert_eq!(states.has(StateBits::DISABLED), disabled, "{button}");
}

/// Pastes the invite, presses Join game and forgets the commands that sent.
fn connecting() -> Page {
    let mut page = multiplayer();
    paste(&mut page, INVITE);
    page.press("button \"Join game\"");
    page.take_commands();
    page
}

fn assert_idle(page: &mut Page) {
    assert!(page.try_find("button \"Cancel\"").is_err());
    assert_disabled(page, "button \"Host game\"", false);
    assert_invite(page, INVITE);
}

#[test]
fn a_pressed_join_reads_connecting_at_once_and_is_sent_only_once() {
    let mut page = multiplayer();
    paste(&mut page, INVITE);
    page.press("field \"invite\"");
    page.key(KeyCode::Enter);
    // No tick has passed since the press.
    assert_disabled(&mut page, "button \"Connecting…\"", true);
    assert_disabled(&mut page, "button \"Host game\"", true);
    page.find("button \"Cancel\"");
    page.key(KeyCode::Enter);
    page.give_input(Input::Joining(JoinState::Connecting));
    page.still();
    let joins = page.take_commands();
    assert_eq!(
        joins,
        vec![
            SessionCommand::WatchLobbies(false),
            SessionCommand::Join {
                invite: INVITE.into(),
                name: String::new(),
            },
        ]
    );
}

#[test]
fn a_failed_join_says_why_and_keeps_the_invite() {
    for (failure, notice) in [
        (JoinFailure::BadInvite, "That invite isn't valid."),
        (JoinFailure::Offline, "You're offline."),
        (JoinFailure::NoAnswer, "The host isn't answering."),
    ] {
        let mut page = connecting();
        page.give_input(Input::Joining(JoinState::Failed(failure)));
        page.still();
        page.find(&format!("text \"{notice}\""));
        assert_idle(&mut page);
        assert_eq!(
            page.take_commands(),
            vec![SessionCommand::WatchLobbies(true)]
        );
    }
}

#[test]
fn cancel_stops_the_join_and_a_late_failure_says_nothing() {
    let mut page = connecting();
    page.still();
    page.press("button \"Cancel\"");
    page.still();
    assert_idle(&mut page);
    assert_eq!(
        page.take_commands(),
        vec![
            SessionCommand::CancelJoin,
            SessionCommand::WatchLobbies(true),
        ]
    );
    page.give_input(Input::Joining(JoinState::Cancelled));
    page.give_input(Input::Joining(JoinState::Failed(JoinFailure::NoAnswer)));
    page.still();
    assert!(page.try_find("text \"The host isn't answering.\"").is_err());
}

#[test]
fn leaving_the_multiplayer_page_cancels_the_join() {
    let mut page = connecting();
    page.still();
    back(&mut page);
    assert_eq!(page.take_commands(), vec![SessionCommand::CancelJoin]);
    page.press("button \"Multiplayer\"");
    page.still();
    assert_idle(&mut page);
}

#[test]
fn an_open_game_reads_connecting_until_its_room_arrives() {
    let mut page = multiplayer();
    page.give_input(Input::Lobbies(vec![LobbyOffer {
        invite: INVITE.into(),
        host: "Sam".into(),
        format: "constructed".into(),
        open_seats: 1,
        seats: 2,
    }]));
    page.still();
    page.press("region \"Open game 1\" > button \"Join\"");
    assert_disabled(
        &mut page,
        "region \"Open game 1\" > button \"Connecting…\"",
        true,
    );
    page.find("button \"Cancel\"");
    page.take_commands();
    page.give_input(Input::Room(room(1, true)));
    page.still();
    page.find("toggle \"Ready\"");
    assert!(page.take_commands().is_empty());
}

#[test]
fn continue_to_a_joined_game_opens_the_multiplayer_page_connecting() {
    let mut page = super::page(vec![
        FixtureMessage::response(LIST_AGENTS, &super::super::agents()),
        FixtureMessage::Event {
            event: OPEN.to_owned(),
            payload: "start".into(),
        },
        FixtureMessage::response("rejoin_room", &()),
    ]);
    page.give_input(Input::SavedGame(Continuable::Joined { host: "Sam".into() }));
    page.still();
    page.take_commands();
    page.press("button \"Continue\"");
    page.still();
    assert_disabled(&mut page, "button \"Connecting…\"", true);
    page.find("button \"Cancel\"");
    assert_eq!(
        page.take_commands(),
        vec![SessionCommand::Rejoin {
            name: String::new()
        }]
    );
}
