//! The room's card and the session commands and platform requests its presses send. A frame
//! check cannot observe a command or a copied link.

use super::page;
use app_client::command::{Request, SessionCommand};
use app_client::driver::{OPEN, Page};
use app_client::{Failure, Input};
use kit_frame::frame::StateBits;
use vellum_protocol::ipc::{FixtureMessage, LIST_AGENTS};
use vellum_protocol::multiplayer::{RoomState, RoomView, SeatPlayer, SeatView};

const INVITE: &str = "https://playvellum.com/j#AQBkZWFkYmVlZmRlYWRiZWVmZGVhZGJlZWZkZWFkYmVlZg";

fn seat(player: SeatPlayer, deck: Option<&str>, ready: bool) -> SeatView {
    SeatView {
        player,
        deck: deck.map(str::to_owned),
        ready,
        connected: true,
    }
}

/// A constructed room of three seats, Sam hosting with Alex ready and one open seat, as the
/// player in seat `you` sees it.
fn room(you: u8, alex_ready: bool) -> RoomView {
    RoomView {
        format: "constructed".to_owned(),
        invite: INVITE.to_owned(),
        seats: vec![
            seat(
                SeatPlayer::Host { name: "Sam".into() },
                Some("legacy-lands"),
                false,
            ),
            seat(
                SeatPlayer::Guest {
                    name: "Alex".into(),
                },
                alex_ready.then_some("legacy-doomsday"),
                alex_ready,
            ),
            seat(SeatPlayer::Open, None, false),
        ],
        you,
        state: RoomState::Gathering,
    }
}

/// The main menu, then the room `room` arriving.
fn in_room(room: RoomView) -> Page {
    let mut page = page(
        vec![
            FixtureMessage::response(LIST_AGENTS, &super::agents()),
            FixtureMessage::Event {
                event: OPEN.to_owned(),
                payload: "start".into(),
            },
        ]
        .into_iter()
        // The session's answers to the room's commands, by the names a recording gives them.
        .chain(
            ["add_seat", "start_room", "pick_deck", "ready", "leave_room"]
                .map(|command| FixtureMessage::response(command, &())),
        )
        .collect(),
    );
    page.give_input(Input::Room(room));
    page.still();
    page.take_commands();
    page
}

fn requests(page: &mut Page) -> Vec<Request> {
    std::iter::from_fn(|| page.next_request()).collect()
}

#[test]
fn the_host_seats_the_ai_copies_the_invite_and_starts_once_every_guest_is_ready() {
    let mut page = in_room(room(0, false));
    // The player's own seat holds their name as a text field; the other seats show names.
    page.find("field \"your name\"");
    page.find("text \"Alex\"");
    assert!(
        page.find("button \"Start\"")
            .states()
            .has(StateBits::DISABLED)
    );
    page.press("button \"Add AI\"");
    page.still();
    assert_eq!(
        page.take_commands(),
        vec![SessionCommand::AddSeat { agent: true }]
    );
    requests(&mut page);
    page.press("button \"Copy invite link\"");
    page.still();
    assert!(requests(&mut page).contains(&Request::Copy(INVITE.to_owned())));
    page.give_input(Input::Room(room(0, true)));
    page.still();
    page.press("button \"Start\"");
    page.still();
    assert_eq!(page.take_commands(), vec![SessionCommand::StartRoom]);
}

#[test]
fn a_guest_picks_a_deck_says_it_is_ready_and_leaves_with_the_close_button() {
    let mut page = in_room(room(1, false));
    page.find("field \"your name\"");
    page.find("text \"Sam\"");
    assert!(page.try_find("button \"Start\"").is_err());
    page.press("button \"YOUR DECK\"");
    page.still();
    page.press("menuitem \"Lands\"");
    page.still();
    assert_eq!(
        page.take_commands(),
        vec![SessionCommand::PickDeck("legacy-lands".to_owned())]
    );
    page.press("toggle \"Ready\"");
    page.still();
    assert_eq!(page.take_commands(), vec![SessionCommand::Ready(true)]);
    page.press("button \"close\"");
    page.still();
    assert_eq!(page.take_commands(), vec![SessionCommand::LeaveRoom]);
    page.find("button \"Host game\"");
}

#[test]
fn a_join_refused_for_another_version_offers_update_once_a_newer_one_is_ready() {
    let mut page = in_room(room(1, false));
    page.give_input(Input::Failure(Failure::VersionMismatch));
    page.still();
    assert!(page.try_find("button \"Update\"").is_err());
    page.give_input(Input::UpdateReady(true));
    page.still();
    requests(&mut page);
    page.press("button \"Update\"");
    page.still();
    assert!(requests(&mut page).contains(&Request::UpdateNow));
}
