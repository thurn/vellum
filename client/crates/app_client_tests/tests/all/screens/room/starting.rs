//! The Room page between the start of its game and the game's first view. The page is up for
//! only a few frames then, so each one is looked at.

use super::{in_room, room, seat};
use app_client::Input;
use app_client::driver::{Duration, Page};
use app_screens::screens::Screen;
use app_screens::screens::start::Message;
use kit_base::geometry::Rect;
use kit_frame::frame::StateBits;
use kit_ui::element::Action;
use vellum_protocol::SessionId;
use vellum_protocol::multiplayer::{RoomState, RoomView, SeatPlayer};
use vellum_protocol::protocol::Status;
use vellum_protocol::testing::{ScriptBuilder, ViewBuilder};

const RETURN: &str = "button \"Return to Game\"";

/// The room as the host's broadcast leaves it once Start is pressed: the AI has the open seat.
fn gathered(you: u8) -> RoomView {
    let mut room = room(you, true);
    room.seats[2] = seat(SeatPlayer::Agent, None, false);
    room
}

fn playing(you: u8) -> RoomView {
    let mut room = gathered(you);
    room.state = RoomState::Playing {
        session: SessionId(1),
    };
    room
}

fn first_view() -> Input {
    let mut view = ViewBuilder::sample();
    view.script(ScriptBuilder::reset().build());
    let mut update = view.update();
    update.session = SessionId(1);
    update.view.status = Status::Thinking;
    Input::Update(Box::new(update))
}

/// The bounds of the three seats and of the card's last control.
fn card(page: &mut Page, you: u8) -> [Rect; 4] {
    let last = if you == 0 {
        "button \"Start\""
    } else {
        "button \"Copy invite link\""
    };
    [
        "region \"seat 1\"",
        "region \"seat 2\"",
        "region \"seat 3\"",
        last,
    ]
    .map(|locator| page.find(locator).rect())
}

/// Looks at every frame of the next second: none offers to return to the game, and while the
/// Room page is still up its card stands where `before` found it.
fn watch(page: &mut Page, you: u8, before: [Rect; 4], order: &str) {
    for frame in 0..60 {
        assert!(
            page.try_find(RETURN).is_err(),
            "seat {you}, {order}, frame {frame} offers to return to the game"
        );
        if page.client_mut().screen() == Screen::Start {
            assert_eq!(
                card(page, you),
                before,
                "seat {you}, {order}, frame {frame}"
            );
        }
        page.step(Duration(16_000_000));
    }
}

#[test]
fn a_starting_game_goes_from_the_room_to_the_table_with_nothing_moving() {
    for you in [0, 1] {
        let mut page = in_room(gathered(you));
        let before = card(&mut page, you);
        page.give_input(Input::Room(playing(you)));
        watch(&mut page, you, before, "room first");
        assert_eq!(page.client_mut().screen(), Screen::Start);
        for control in ["field \"your name\"", "button \"close\""] {
            assert!(page.find(control).states().has(StateBits::DISABLED));
        }
        page.give_input(first_view());
        watch(&mut page, you, before, "room first, view here");
        assert_eq!(page.client_mut().screen(), Screen::Game);

        let mut page = in_room(gathered(you));
        let before = card(&mut page, you);
        page.give_input(first_view());
        watch(&mut page, you, before, "view first");
        page.give_input(Input::Room(playing(you)));
        watch(&mut page, you, before, "view first, room here");
        assert_eq!(page.client_mut().screen(), Screen::Game);
    }
}

#[test]
fn the_room_page_of_a_game_under_way_still_returns_to_it() {
    for you in [0, 1] {
        let mut page = in_room(gathered(you));
        page.give_input(Input::Room(playing(you)));
        // The screen stops waiting for a first view, and the room is heard from again.
        page.client_mut().dispatch(&Action::new(Message::Leave));
        page.give_input(Input::Room(playing(you)));
        page.still();
        page.press(RETURN);
        page.still();
        assert_eq!(page.client_mut().screen(), Screen::Game);
    }
}
