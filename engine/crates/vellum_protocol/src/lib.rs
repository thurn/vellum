//! The wire types Vellum's interfaces read: the [`PlayerView`](protocol::PlayerView) protocol,
//! the scripts that animate one view into the next ([`script`]), prompts ([`prompt`]) and the
//! app's IPC names and messages ([`ipc`]). It also supplies the session ID allocator and
//! the wire fingerprint of the protocol's Rust definitions. The engine session and clients such as
//! the client use the same protocol.

pub mod card_records;
mod decks;
mod game_mode;
pub mod ipc;
pub mod match_play;
pub mod multiplayer;
mod performance_probe;
pub mod prompt;
pub mod protocol;
pub mod script;
mod session_ids;
pub mod sideboard;
mod supplement;
#[cfg(any(test, feature = "testing"))]
pub mod testing;
mod wire_fingerprint;

use std::fmt;
use std::path::Path;

use vellum_messages::Msg;

use crate::prompt::MsgText;
use serde::{Deserialize, Serialize};

pub use decks::{COMMANDER_FORMAT, DECKS, DeckChoice, RANDOM_DECK};
pub use game_mode::{CONSTRUCTED_MODE, DANDAN_MODE, ModeError, ModuleCompatibility, SelectedMode};
pub use match_play::{MatchLength, MatchOptions};
pub use performance_probe::performance_probe;
pub use protocol::{CandidateIndex, DecisionId, PlayerView, SessionId, Status, StopsSetting};
pub use session_ids::SessionIds;
pub use supplement::{SeatSupplement, SupplementLists};
pub use vellum_card::{Seat, SheetId, StickerFace, StickerKind, throw};

/// The wire and save representation of a release. The card vocabulary
/// computes landings without depending on serde.
#[derive(Serialize, Deserialize)]
#[serde(remote = "throw::Release")]
pub struct ReleaseFields {
    x: i32,
    y: i32,
    vx: i32,
    vy: i32,
    yaw: i32,
}

/// The lowercase hexadecimal fingerprint of the Rust definitions of the protocol's wire types.
pub const WIRE_HASH: &str = env!("VELLUM_WIRE_HASH");

/// The wire fingerprint extended with additional definitions in order.
pub fn wire_hash(extra: &[&str]) -> String {
    let mut hash = u64::from_str_radix(WIRE_HASH, 16).expect("build.rs emits a hex hash");
    hash = extra.iter().fold(hash, |hash, definition| {
        wire_fingerprint::definition(hash, definition)
    });
    format!("{hash:016x}")
}

/// An agent a human can play against.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentView {
    pub name: String,
    /// What a human calls it.
    pub title: Msg,
    pub description: Msg,
}

/// A view of one session, as the app sends it to the UI.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GameUpdate {
    /// Session numbers only grow, so the UI can drop a view from a replaced game.
    pub session: SessionId,
    pub view: PlayerView,
}

/// Why a session could not start or take a command. Commands return it to the UI as is.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum SessionError {
    UnknownAgent {
        name: String,
    },
    UnknownCard {
        name: String,
    },
    /// The decklists do not make a game.
    Deck {
        reason: Msg,
    },
    /// The command names a session other than the one in progress: it was replaced, or never
    /// started.
    StaleSession {
        session: SessionId,
    },
    /// No decision of the human's is open: the agent is deciding, the open one was answered
    /// already, or the game is over.
    NotDeciding,
    /// The command came from seat `seat`, which does not answer the open decision: seat
    /// `decider` does. In a game of several humans, each answers only its own decisions.
    NotYourDecision {
        seat: u8,
        decider: u8,
    },
    /// The command names seat `seat`, which no human of the game plays.
    NotHuman {
        seat: u8,
    },
    /// The answer names a decision other than the open one.
    StaleDecision {
        decision: DecisionId,
        open: DecisionId,
    },
    NoSuchCandidate {
        index: CandidateIndex,
        candidates: usize,
    },
    /// The open decision is not part of a cast the human may take back.
    NotCancellable,
    /// The human has no answer to take back: none since the opponent last decided or since
    /// something came out they could not know before.
    NothingToUndo,
    /// The open decision is no priority from which to pass on to a later stop.
    NoPassOn,
    /// The open decision offers no shortcut numbered `offer`
    /// ([`crate::protocol::DecisionView::shortcuts`]).
    NoShortcut {
        offer: u16,
    },
    /// No shortcut numbered `proposal` waits for this player's answer, or for its proposer to
    /// take it back ([`crate::protocol::ProposalView::proposal`]).
    NoProposal {
        proposal: u32,
    },
    /// The session does not hold the state of the open decision's prompt: a click has nothing
    /// to change, and the decision is answered by its candidates.
    PromptNotHeld,
    /// The click names a state of the open prompt other than the one it is in.
    StalePrompt {
        revision: u32,
        open: u32,
    },
    /// The session's thread has ended.
    Ended,
    /// The text given to join a game is not an invite.
    BadInvite,
    /// This app is a guest in a game another player's app hosts, and its connection to the
    /// host is down.
    Disconnected,
    /// This app is a guest in a game another player's app hosts, which takes only the commands
    /// of the guest's own seat.
    NotHost,
    BadReplay {
        reason: Msg,
    },
    /// The replay file was written by a newer build, in a format version this build cannot
    /// read: `found` is the file's, `supported` the newest this build reads. The file may be
    /// fine, so it is left alone.
    NewerFormat {
        found: u32,
        supported: u32,
    },
    Io {
        reason: Msg,
    },
}

impl SessionError {
    /// The error for a failed read or write of `path`.
    pub fn io(path: &Path) -> impl FnOnce(std::io::Error) -> SessionError + '_ {
        move |e| SessionError::Io {
            reason: Msg::error_io(path.display().to_string(), e.to_string()),
        }
    }
}

impl fmt::Display for SessionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SessionError::UnknownAgent { name } => write!(f, "no agent is named {name:?}"),
            SessionError::UnknownCard { name } => write!(f, "no card is named {name:?}"),
            SessionError::Deck { reason } => {
                write!(f, "the decks do not make a game: {}", MsgText(reason))
            }
            SessionError::StaleSession { session } => {
                write!(f, "game {} is not in progress", session.0)
            }
            SessionError::NotDeciding => write!(f, "no decision is open"),
            SessionError::NotYourDecision { seat, decider } => {
                write!(f, "seat {seat} does not decide: seat {decider} does")
            }
            SessionError::NotHuman { seat } => write!(f, "no human plays seat {seat}"),
            SessionError::StaleDecision { decision, open } => write!(
                f,
                "decision {} of game {} is not the open one, {} of game {}",
                decision.seq, decision.session.0, open.seq, open.session.0
            ),
            SessionError::NoSuchCandidate { index, candidates } => {
                write!(f, "candidate {} of {candidates}", index.0)
            }
            SessionError::NotCancellable => write!(f, "nothing being cast can be taken back"),
            SessionError::NothingToUndo => write!(f, "no answer to take back"),
            SessionError::NoPassOn => write!(f, "no later stop to pass on to"),
            SessionError::NoShortcut { offer } => write!(f, "no shortcut {offer} is offered"),
            SessionError::NoProposal { proposal } => {
                write!(f, "no shortcut proposal {proposal} is open")
            }
            SessionError::PromptNotHeld => write!(f, "the open prompt takes no clicks"),
            SessionError::StalePrompt { revision, open } => write!(
                f,
                "state {revision} of the open prompt is not the one it is in, {open}"
            ),
            SessionError::Ended => write!(f, "the session has ended"),
            SessionError::BadInvite => write!(f, "not a Vellum invite"),
            SessionError::Disconnected => write!(f, "the host can't be reached"),
            SessionError::NotHost => write!(f, "the host's app plays this game"),
            SessionError::BadReplay { reason } => write!(f, "not a replay: {}", MsgText(reason)),
            SessionError::NewerFormat { found, supported } => write!(
                f,
                "the file is version {found}, from a newer build: this one reads up to {supported}"
            ),
            SessionError::Io { reason } => write!(f, "{}", MsgText(reason)),
        }
    }
}

impl std::error::Error for SessionError {}

/// The UI's request for a game: the decks it names against `agent`, the human in seat 0 under
/// the smart stops.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StartRequest {
    #[serde(default, skip_serializing_if = "MatchLength::is_one")]
    pub match_length: MatchLength,
    pub agent: String,
    /// The game's seed; none picks one from the clock.
    pub seed: Option<u32>,
    /// Deal the game the AI judges fairest of many, searched from the seed ([`crate::fair`]).
    #[serde(default)]
    pub fair: bool,
    /// The human's deck, by key from [`DECKS`], or [`RANDOM_DECK`]. A request from before this
    /// field existed names no deck and gets [`RANDOM_DECK`]. A shared deck is the one library
    /// both players draw from, and then `opponent_deck` is ignored.
    #[serde(default = "random_deck")]
    pub deck: String,
    /// The opponent's deck, by key from [`DECKS`] (a constructed one), or [`RANDOM_DECK`].
    /// None plays the mirror of `deck`, as every request did before this field existed.
    #[serde(default)]
    pub opponent_deck: Option<String>,
    /// The engine steps the ladder's champion searches a decision when it is `agent`, which
    /// the start screen's effort slider sets. None, or another agent, keeps the agent's own.
    #[serde(default)]
    pub work: Option<u64>,
    /// Stable mode and setup data. Older requests infer their mode from the legacy fields.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<SelectedMode>,
    /// Historical format name for older requests. New callers select a mode by ID.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub format: Option<String>,
    /// The number of AI opponents, defaulting to one. The mode assigns their decks.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub opponents: Option<u8>,
    /// Whether the game is played for ante: each player puts a random card of their deck into
    /// the ante zone, and the winner owns every card there
    /// ([CR 407.2](https://yawgatog.com/resources/magic-rules/#R4072)). A shared deck can't be.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub ante: bool,
    /// The Attraction deck and sticker sheets each seat brings, the human's first. A seat with
    /// none here, or past the end, brings what its deck lists.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub supplements: Vec<Option<SupplementLists>>,
}

/// The deck key a [`StartRequest`] names when it names none: [`RANDOM_DECK`].
fn random_deck() -> String {
    RANDOM_DECK.to_owned()
}
