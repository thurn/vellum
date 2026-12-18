//! The room of a game with several human players, which the host and every guest see before
//! the game, and the presses on its card: the host's seat controls, Start and Play again, and
//! the guest's deck, Ready and Leave.

use kit_scene::Context;
use vellum_protocol::multiplayer::{RoomState, RoomView};

use super::menu::MenuAction;
use super::{Command, DeckPick, Request, State, Waiting};

/// The room's messages: the room as the app last heard it, and the presses on its card.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RoomMessage {
    /// The room changed (`Input::Room`).
    Shown(RoomView),
    /// The host plays the open seat at this index with the AI (`agent`), or opens the AI's seat
    /// again.
    SeatAgent { seat: u8, agent: bool },
    /// The host removes the guest in this seat.
    Remove(u8),
    /// The host starts the game.
    Start,
    /// After the game, the host gathers the room again with the same seats and decks.
    PlayAgain,
    /// Copy the invite link, or share it on a phone.
    Invite,
    /// The guest picks this deck, and its dropdown closes.
    Deck(DeckPick),
    /// The guest says whether it is ready.
    Ready(bool),
    /// The guest leaves the room.
    Leave,
}

/// What the room's card asks of the session.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RoomCommand {
    SeatAgent {
        seat: u8,
        agent: bool,
    },
    Remove(u8),
    Start,
    PlayAgain,
    /// The guest's deck, by key from `DECKS`.
    Deck(String),
    Ready(bool),
    Leave,
}

/// Handles the room's messages. Returns whether the screen changed.
pub(super) fn update(
    state: &mut State,
    message: &RoomMessage,
    context: &mut Context<'_, Command, Request>,
) -> bool {
    let command = |context: &mut Context<'_, Command, Request>, command| {
        context.command(Command::Room(command));
    };
    match message {
        RoomMessage::Shown(room) => {
            let playing = |room: Option<&RoomView>| {
                room.is_some_and(|room| matches!(room.state, RoomState::Playing { .. }))
            };
            // The game's first view takes the player from the room to the table, as a fair
            // deal's does (`Waiting::Deal`).
            if playing(Some(room)) && !playing(state.multiplayer.room.as_ref()) {
                state.waiting = Waiting::Deal;
            }
            state.multiplayer.room = Some(room.clone());
        }
        &RoomMessage::SeatAgent { seat, agent } => {
            command(context, RoomCommand::SeatAgent { seat, agent });
        }
        &RoomMessage::Remove(seat) => command(context, RoomCommand::Remove(seat)),
        RoomMessage::Start => command(context, RoomCommand::Start),
        RoomMessage::PlayAgain => command(context, RoomCommand::PlayAgain),
        RoomMessage::Invite => {
            let Some(room) = &state.multiplayer.room else {
                return false;
            };
            context.request(Request::ShareInvite(room.invite.clone()));
            return false;
        }
        RoomMessage::Deck(pick) => {
            state.open = None;
            command(context, RoomCommand::Deck(pick.key().to_owned()));
        }
        &RoomMessage::Ready(ready) => command(context, RoomCommand::Ready(ready)),
        RoomMessage::Leave => {
            state.multiplayer.room = None;
            state.open = None;
            command(context, RoomCommand::Leave);
            context.request(Request::Menu(MenuAction::Back));
        }
    }
    true
}
