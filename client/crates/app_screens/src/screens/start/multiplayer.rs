//! The Multiplayer page's state and messages: the format a host picks, the player's name and
//! the invite being typed, and what the page offers to go back to.

use kit_scene::Context;
use vellum_protocol::MatchOptions;
use vellum_protocol::multiplayer::LobbyOffer;

use crate::links::PeerLink;

use super::{Command, DeckPick, FormatPick, Message, Request, RoomCommand, State};

/// The control whose press started the join in progress, which shows `Connecting…`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Connecting {
    /// Join game, under the invite field.
    Invite,
    /// Rejoin, which the main menu's Continue also presses.
    Rejoin,
    /// The Join of the open game with this invite.
    Lobby(String),
}

/// The Multiplayer page and the room under it.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub(super) struct Multiplayer {
    /// The player's name as the name field of their own seat holds it. Empty shows as
    /// "Player".
    pub(super) name: String,
    /// The invite link or code on the Multiplayer page.
    pub(super) invite: String,
    /// The open rooms currently offered by known peers.
    pub(super) lobbies: Vec<LobbyOffer>,
    /// The connections to the other players' apps, which Developer Settings lists.
    pub(super) links: Vec<PeerLink>,
    watching_lobbies: bool,
    /// The host's choices for the next Constructed room.
    pub(super) options: MatchOptions,
    /// The join in progress, during which no other game can be joined or hosted.
    pub(super) connecting: Option<Connecting>,
    /// The name of the host of the game this app last joined, which Rejoin offers.
    pub(super) rejoin: Option<String>,
    /// Whether a hosted game was left unfinished, which Resume offers.
    pub(super) resumable: bool,
    /// The room this app hosts or has joined, as it last heard it.
    pub(super) room: Option<vellum_protocol::multiplayer::RoomView>,
    /// Whether Copy invite link was the room's last press, so that its label says "Copied".
    pub(super) copied: bool,
}

/// The seats a room of `format` opens with: a Commander pod of four, and two for the others.
pub(super) fn opening_seats(format: FormatPick) -> u8 {
    match format {
        FormatPick::Commander => super::DEFAULT_OPPONENTS + 1,
        FormatPick::Constructed | FormatPick::Dandan => 2,
    }
}

/// Whether `message` belongs to the Multiplayer page.
pub(super) fn handles(message: &Message) -> bool {
    matches!(
        message,
        Message::SavedName(_)
            | Message::Name(_)
            | Message::Invite(_)
            | Message::Join
            | Message::JoinLobby(_)
            | Message::Lobbies(_)
            | Message::Links(_)
            | Message::WatchLobbies(_)
            | Message::Host(..)
            | Message::HostMatchLength(_)
            | Message::HostAnte
            | Message::Rejoin
            | Message::ResumeHosted
            | Message::CancelJoin
            | Message::LeftMultiplayer
            | Message::JoinEnded
            | Message::Offers { .. }
    )
}

/// Makes `held` the same as `new`, and says whether it was different.
fn replace<T: Clone + PartialEq>(held: &mut Vec<T>, new: &[T]) -> bool {
    let changed = held != new;
    if changed {
        *held = new.to_vec();
    }
    changed
}

/// Handles the Multiplayer page's messages. Returns whether the screen changed.
pub(super) fn update(
    state: &mut State,
    message: &Message,
    context: &mut Context<'_, Command, Request>,
) -> bool {
    let starts = matches!(
        message,
        Message::Join
            | Message::JoinLobby(_)
            | Message::Host(..)
            | Message::Rejoin
            | Message::ResumeHosted
    );
    // A second press in the frame that disables the controls sends nothing.
    if starts && state.multiplayer.connecting.is_some() {
        return false;
    }
    match message {
        Message::SavedName(name) => {
            state.multiplayer.name = name.clone().unwrap_or_default();
        }
        Message::Name(name) => {
            state.multiplayer.name.clone_from(name);
            context.request(Request::SaveName(name.clone()));
            // The name field is in the player's own seat, and the other players see the change.
            let gathering = (state.multiplayer.room.as_ref()).is_some_and(|room| {
                room.state == vellum_protocol::multiplayer::RoomState::Gathering
            });
            if gathering {
                context.command(Command::Room(RoomCommand::Rename(name.clone())));
            }
        }
        Message::Invite(text) => state.multiplayer.invite.clone_from(text),
        Message::Lobbies(lobbies) => {
            return state.multiplayer.watching_lobbies
                && replace(&mut state.multiplayer.lobbies, lobbies);
        }
        Message::Links(links) => return replace(&mut state.multiplayer.links, links),
        &Message::WatchLobbies(watch) => {
            if state.multiplayer.watching_lobbies == watch {
                return false;
            }
            state.multiplayer.watching_lobbies = watch;
            // The list stays while one of its games is being joined.
            if !watch && state.multiplayer.connecting.is_none() {
                state.multiplayer.lobbies.clear();
            }
            context.command(Command::WatchLobbies(watch));
        }
        Message::Join | Message::JoinLobby(_) => {
            let invite = match message {
                Message::JoinLobby(invite) => invite,
                _ => state.multiplayer.invite.trim(),
            };
            if invite.is_empty() {
                return false;
            }
            state.multiplayer.connecting = Some(match message {
                Message::JoinLobby(invite) => Connecting::Lobby(invite.clone()),
                _ => Connecting::Invite,
            });
            context.command(Command::Join {
                invite: invite.to_owned(),
                name: state.multiplayer.name.clone(),
            });
        }
        Message::HostMatchLength(length) => state.multiplayer.options.match_length = *length,
        Message::HostAnte => state.multiplayer.options.ante = !state.multiplayer.options.ante,
        &Message::Host(format, options) => host(state, format, options, context),
        Message::Rejoin => {
            state.multiplayer.connecting = Some(Connecting::Rejoin);
            context.command(Command::Rejoin {
                name: state.multiplayer.name.clone(),
            });
        }
        Message::CancelJoin => {
            if state.multiplayer.connecting.take().is_none() {
                return false;
            }
            context.command(Command::CancelJoin);
        }
        Message::LeftMultiplayer => {
            state.multiplayer.lobbies.clear();
            if state.multiplayer.connecting.take().is_some() {
                context.command(Command::CancelJoin);
            }
        }
        Message::JoinEnded => return state.multiplayer.connecting.take().is_some(),
        Message::ResumeHosted => context.command(Command::ResumeHosted),
        Message::Offers { rejoin, resumable } => {
            state.multiplayer.rejoin.clone_from(rejoin);
            state.multiplayer.resumable = *resumable;
        }
        _ => return false,
    }
    true
}

/// Opens a room with the selected format's deck and the options the host saw.
fn host(
    state: &mut State,
    format: FormatPick,
    options: MatchOptions,
    context: &mut Context<'_, Command, Request>,
) {
    state.open = None;
    let deck = match format {
        FormatPick::Commander => state.commander,
        FormatPick::Dandan => DeckPick::first_shared(),
        FormatPick::Constructed => state.deck,
    };
    context.command(Command::OpenRoom {
        format,
        seats: opening_seats(format),
        options,
        deck: deck.key().to_owned(),
        name: state.multiplayer.name.clone(),
    });
}
