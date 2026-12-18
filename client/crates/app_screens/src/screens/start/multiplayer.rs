//! The Multiplayer page's state and messages: the host setup's choices, the player's name and
//! the invite being typed, and what the page offers to go back to.

use kit_scene::Context;

use super::{Command, DeckPick, FormatPick, Message, Request, SEATS, State};

/// The Multiplayer page and the host setup under it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Multiplayer {
    /// The format of the game the host setup opens a room for.
    pub(super) format: FormatPick,
    /// How many seats the room has, from `SEATS`, in a format that allows a choice.
    pub(super) seats: u8,
    /// The player's name as the Your name field holds it. Empty shows as "Player".
    pub(super) name: String,
    /// The invite link or code the Join game field holds.
    pub(super) invite: String,
    /// The name of the host of the game this app last joined, which Rejoin offers.
    pub(super) rejoin: Option<String>,
    /// Whether a hosted game was left unfinished, which Resume offers.
    pub(super) resumable: bool,
    /// The room this app hosts or has joined, as it last heard it.
    pub(super) room: Option<vellum_protocol::multiplayer::RoomView>,
}

impl Multiplayer {
    /// The seats the room opens with: a Dandân game has two, and the other formats have the
    /// count the host chose.
    pub(super) fn seats(&self) -> u8 {
        if self.format == FormatPick::Dandan {
            2
        } else {
            self.seats
        }
    }
}

impl Default for Multiplayer {
    fn default() -> Self {
        Self {
            format: FormatPick::Constructed,
            seats: *SEATS.start(),
            name: String::new(),
            invite: String::new(),
            rejoin: None,
            resumable: false,
            room: None,
        }
    }
}

/// Whether `message` belongs to the Multiplayer page.
pub(super) fn handles(message: &Message) -> bool {
    matches!(
        message,
        Message::SavedName(_)
            | Message::Name(_)
            | Message::Invite(_)
            | Message::Paste
            | Message::Join
            | Message::HostFormat(_)
            | Message::Seats(_)
            | Message::Create
            | Message::Rejoin
            | Message::ResumeHosted
            | Message::Offers { .. }
    )
}

/// Handles the Multiplayer page's messages. Returns whether the screen changed.
pub(super) fn update(
    state: &mut State,
    message: &Message,
    context: &mut Context<'_, Command, Request>,
) -> bool {
    match message {
        Message::SavedName(name) => {
            state.multiplayer.name = name.clone().unwrap_or_default();
        }
        Message::Name(name) => {
            state.multiplayer.name.clone_from(name);
            context.request(Request::SaveName(name.clone()));
        }
        Message::Invite(text) => state.multiplayer.invite.clone_from(text),
        Message::Paste => context.request(Request::PasteInvite),
        Message::Join => {
            let invite = state.multiplayer.invite.trim().to_owned();
            if invite.is_empty() {
                return false;
            }
            context.command(Command::Join {
                invite,
                name: state.multiplayer.name.clone(),
            });
        }
        Message::HostFormat(format) => {
            state.open = None;
            state.multiplayer.format = *format;
        }
        Message::Seats(count) => {
            if SEATS.contains(count) {
                state.multiplayer.seats = *count;
            }
        }
        Message::Create => {
            let format = state.multiplayer.format;
            let deck = match format {
                FormatPick::Commander => state.commander,
                FormatPick::Dandan => DeckPick::first_shared(),
                FormatPick::Constructed => state.deck,
            };
            context.command(Command::OpenRoom {
                format,
                seats: state.multiplayer.seats(),
                deck: deck.key().to_owned(),
                name: state.multiplayer.name.clone(),
            });
        }
        Message::Rejoin => context.command(Command::Rejoin {
            name: state.multiplayer.name.clone(),
        }),
        Message::ResumeHosted => context.command(Command::ResumeHosted),
        Message::Offers { rejoin, resumable } => {
            state.multiplayer.rejoin.clone_from(rejoin);
            state.multiplayer.resumable = *resumable;
        }
        _ => return false,
    }
    true
}
