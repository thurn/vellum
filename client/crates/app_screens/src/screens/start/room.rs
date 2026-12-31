//! The room of a game with several human players, which the host and every guest see before
//! the game, and the presses on its card: the host's seat controls, Start and Play again, each
//! player's deck, and the guest's Ready and Leave.

use kit_scene::Context;
use vellum_protocol::SupplementLists;
use vellum_protocol::multiplayer::{RoomState, RoomView};

use super::menu::MenuAction;
use super::{Command, DeckPick, FormatPick, ModeMenu, Request, State, Waiting};

/// The room's messages: the room as the app last heard it, and the presses on its card.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RoomMessage {
    /// The room changed (`Input::Room`).
    Shown(RoomView),
    /// The host adds an open seat, or one the AI plays (`agent`).
    AddSeat { agent: bool },
    /// The host removes the seat at this index.
    RemoveSeat(u8),
    /// The host starts the game.
    Start,
    /// After the game, the host gathers the room again with the same seats and decks.
    PlayAgain,
    /// Copy the invite link, or share it on a phone.
    Invite,
    /// The player picks this deck, and its dropdown closes.
    Deck(FormatPick, DeckPick),
    /// The guest says whether it is ready.
    Ready(bool),
    /// The guest leaves the room.
    Leave,
}

/// What the room's card asks of the session.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RoomCommand {
    AddSeat {
        agent: bool,
    },
    RemoveSeat(u8),
    /// The player's own name.
    Rename(String),
    Start,
    PlayAgain,
    /// The player's deck key in the room's mode.
    Deck(String),
    /// The Attraction deck and sticker sheets the player brings, or `None` for what their deck
    /// lists.
    Supplement(Option<SupplementLists>),
    Ready(bool),
    Leave,
}

/// Recorded rooms can still identify their mode by a legacy format name.
pub(super) fn mode(room: &RoomView, menu: &ModeMenu) -> Option<FormatPick> {
    let id = room.requested_mode_id().ok()?;
    menu.find(id)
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
    if let RoomMessage::Shown(room) = message {
        let playing = |room: Option<&RoomView>| {
            room.is_some_and(|room| matches!(room.state, RoomState::Playing { .. }))
        };
        // The game's first view takes the player from the room to the table, as a fair
        // deal's does (`Waiting::Deal`).
        if playing(Some(room)) && !playing(state.multiplayer.room.as_ref()) {
            state.waiting = Waiting::Deal;
        }
        // Another room (a new invite) has not had its link copied.
        if (state.multiplayer.room.as_ref()).is_none_or(|old| old.invite != room.invite) {
            state.multiplayer.copied = false;
        }
        state.multiplayer.room = Some(room.clone());
        return true;
    }
    // "Copied" lasts until the next press in the room.
    state.multiplayer.copied = false;
    match message {
        RoomMessage::Shown(_) => {}
        &RoomMessage::AddSeat { agent } => command(context, RoomCommand::AddSeat { agent }),
        &RoomMessage::RemoveSeat(seat) => command(context, RoomCommand::RemoveSeat(seat)),
        RoomMessage::Start => {
            state.supplements.refusal = None;
            command(context, RoomCommand::Start);
        }
        RoomMessage::PlayAgain => command(context, RoomCommand::PlayAgain),
        RoomMessage::Invite => {
            let Some(room) = &state.multiplayer.room else {
                return false;
            };
            context.request(Request::ShareInvite(room.invite.clone()));
            state.multiplayer.copied = true;
        }
        RoomMessage::Deck(mode, pick) => {
            state.open = None;
            let id = state.room().and_then(|room| room.requested_mode_id().ok());
            if id != Some(mode.id())
                || mode.setup == super::deck::Setup::Shared
                || mode.pick(pick.key()) != Some(*pick)
            {
                return false;
            }
            // The host forgets what went with the deck before.
            state.supplements.refusal = None;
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
