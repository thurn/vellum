//! The messages between a host's app and a guest's app in a game with several human players.
//!
//! The host's app runs the only engine. Each guest's app sends `Hello` first, then the deck
//! it picks, whether it is ready, and its seat's commands. The host answers with the room
//! while players gather, and during the game with replies to the commands and the views of
//! the guest's own seat. Frames carry one [`Message`] each as compressed JSON (the
//! `vellum_link` crate's wire).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{
    DecisionId, DeckChoice, GameUpdate, MatchOptions, ModeError, RANDOM_DECK, SelectedMode,
    SessionError, SessionId, SupplementLists,
    ipc::{
        CancelProposalRequest, CancelRequest, ChooseRequest, ConcedeRequest, DelegateRequest,
        PassOnRequest, ProposeRequest, RespondRequest, SetStopsRequest, SubmitSideboardRequest,
        UndoRequest,
    },
    match_play::SideboardReply,
    prompt::{ClickReply, ClickRequest},
};

/// One frame between a host and a guest.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Message {
    /// Guest to host, first: the guest's wire fingerprint ([`crate::WIRE_HASH`]), its release
    /// commit (none in a development build), the player's name, which press of Join this is
    /// and the guest's home relay.
    Hello {
        wire: String,
        version: Option<String>,
        /// Fingerprints of enabled modes, keyed by module ID.
        #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
        modules: BTreeMap<String, String>,
        name: String,
        /// Eight random hex digits, new for each press of Join.
        attempt: String,
        /// The index of the guest's home relay in the relay list, if it has one.
        relay: Option<u8>,
    },
    /// Peer to host, first (in place of `Hello`): asks whether this host currently has a
    /// joinable room open.
    Probe {
        wire: String,
    },
    /// Host to peer, in reply to [`Message::Probe`], after which the host closes the link.
    Lobby(Option<LobbySummary>),
    /// Host to guest: the guest holds `seat`.
    Welcome {
        seat: u8,
        room: RoomView,
    },
    /// Host to guest, after which the host closes the link.
    Refused(Refusal),
    /// Host to each guest, whenever the room changes.
    Room(RoomView),
    /// Guest to host: the deck the guest's seat plays, by key from [`crate::DECKS`].
    PickDeck {
        deck: String,
    },
    /// Guest to host: the Attraction deck and sticker sheets the guest's seat brings, in place of
    /// those its deck lists. Nothing brings those its deck lists again.
    PickSupplement {
        supplement: Option<SupplementLists>,
    },
    /// Guest to host: whether the guest is ready to start.
    Ready(bool),
    /// Guest to host, before the start: the name the guest's seat shows from now on.
    Rename {
        name: String,
    },
    /// Guest to host: the guest leaves the room.
    Leave,
    /// Guest to host: a command for the guest's seat, numbered so the reply can name it.
    Command {
        n: u64,
        command: SeatCommand,
    },
    /// Host to guest: the result of the guest's command `n`.
    Reply {
        n: u64,
        reply: SeatReply,
    },
    /// Host to guest: a view drawn for the guest's own seat.
    /// Boxed because a view is far larger than any other message; the JSON is the same.
    Update(Box<GameUpdate>),
    Ping {
        n: u64,
    },
    Pong {
        n: u64,
    },
}

/// A joinable room a host advertises in reply to [`Message::Probe`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct LobbySummary {
    pub host: String,
    pub format: String,
    pub open_seats: u8,
    pub seats: u8,
}

/// A discovered joinable room from a known peer, ready to display on the Multiplayer page.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct LobbyOffer {
    pub invite: String,
    pub host: String,
    pub format: String,
    pub open_seats: u8,
    pub seats: u8,
}

/// Why the host refused a guest.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Refusal {
    /// The two apps are different versions. `version` is the host's release commit.
    Mismatch { version: Option<String> },
    /// Every seat is taken.
    Full,
    /// The game has started, and the guest's key holds no seat in it.
    Started,
}

/// The room as one player sees it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct RoomView {
    /// Stable mode and setup data. Older rooms identify the mode by their format.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<SelectedMode>,
    #[serde(default, skip_serializing_if = "MatchOptions::is_default")]
    pub options: MatchOptions,
    /// Historical name for rooms saved before mode IDs.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub format: String,
    /// The link that invites a player to the room (`vellum_link::Invite::link`), which the
    /// room offers to copy. A guest gets it too: it carries no secret.
    pub invite: String,
    /// Every seat, the host's first.
    pub seats: Vec<SeatView>,
    /// The index in `seats` of the player this view is for.
    pub you: u8,
    pub state: RoomState,
    /// What this player submitted with `PickSupplement`. The others see its counts alone
    /// ([`SeatView`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub supplement: Option<SupplementLists>,
}

impl RoomView {
    /// Resolve a room's mode and verify each occupied deck key against that mode's catalog.
    pub fn normalized_mode(&self, decks: &[DeckChoice]) -> Result<SelectedMode, ModeError> {
        let format = (!self.format.is_empty()).then_some(self.format.as_str());
        let mode = SelectedMode::resolve(self.mode.as_ref(), format, None, decks)?;
        for deck in self.seats.iter().filter_map(|seat| seat.deck.as_deref()) {
            // A room can choose a random deck from any non-shared catalog.
            if deck != RANDOM_DECK
                || !decks
                    .iter()
                    .any(|choice| choice.mode_id == mode.id && !choice.shared)
            {
                mode.check_deck(decks, deck)?;
            }
        }
        Ok(mode)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct SeatView {
    pub player: SeatPlayer,
    /// The seat's deck, by key from [`crate::DECKS`], once one is picked.
    pub deck: Option<String>,
    pub ready: bool,
    /// Whether the seat's player is connected. The host and an AI always are.
    pub connected: bool,
    /// How many cards the Attraction deck the player submitted has.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub attractions: u8,
    /// How many sticker sheets the player submitted.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub sticker_sheets: u8,
}

#[allow(
    clippy::trivially_copy_pass_by_ref,
    reason = "serde passes the field by reference"
)]
fn is_zero(count: &u8) -> bool {
    *count == 0
}

/// Who plays a seat.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SeatPlayer {
    Host {
        name: String,
    },
    Guest {
        name: String,
    },
    /// Nobody yet: a guest who joins may take it, and at the start the AI plays it.
    Open,
    Agent,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RoomState {
    /// The players are joining and picking decks.
    Gathering,
    Playing {
        session: SessionId,
    },
    Over,
}

/// A command a guest gives for its own seat: the `Sessions` command of the same name.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SeatCommand {
    SubmitSideboard(SubmitSideboardRequest),
    Choose(ChooseRequest),
    Click(ClickRequest),
    Cancel(CancelRequest),
    Undo(UndoRequest),
    PassOn(PassOnRequest),
    Delegate(DelegateRequest),
    SetStops(SetStopsRequest),
    Concede(ConcedeRequest),
    Shortcut(ProposeRequest),
    Respond(RespondRequest),
    CancelProposal(CancelProposalRequest),
}

/// The host's answer to a [`SeatCommand`], as a local session answers the same command.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SeatReply {
    Sideboard(SideboardReply),
    Click(Result<ClickReply, SessionError>),
    /// The result of a `Choose`, `Cancel`, `Undo`, `Delegate` or `Shortcut` on `decision`. A refusal lets
    /// the guest retry that decision.
    DecisionAction {
        decision: DecisionId,
        result: Result<(), SessionError>,
    },
    /// The result of a `PassOn`, `SetStops`, `Concede`, `Respond` or `CancelProposal`.
    Done(Result<(), SessionError>),
}
