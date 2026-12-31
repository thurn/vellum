//! What the client core asks of the session and of the platform, and the session's answers
//! (docs/vellum-3d.md, "Hosts"). The host drains these queues after each frame.

use std::path::PathBuf;

pub use vellum_protocol::SessionError;
use vellum_protocol::ipc::{
    CancelProposalRequest, ChooseRequest, ProposeRequest, RespondRequest, SubmitSideboardRequest,
};
use vellum_protocol::match_play::SideboardReply;
use vellum_protocol::prompt::{ClickReply, ClickRequest};
use vellum_protocol::protocol::Side;
use vellum_protocol::{
    DecisionId, MatchOptions, SessionId, StartRequest, StopsSetting, SupplementLists,
};

use crate::settings::Settings;
use app_screens::screens::testing::playground::Card;
use game_play::sound::Music;
use kit_frame::frame::ElementId;
use kit_ui::input::{Rect, Size};

/// One variant for each function of `vellum_session::Sessions` that a player's action calls,
/// carrying that function's own arguments. The host sends it to the session thread and passes
/// the answer back as `Input::Reply`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SessionCommand {
    SubmitSideboard(SubmitSideboardRequest),
    Start(StartRequest),
    Resume,
    Choose(ChooseRequest),
    Click(ClickRequest),
    Cancel(DecisionId),
    Undo(DecisionId),
    /// Propose a shortcut the open decision offers (`Sessions::shortcut`).
    Shortcut(ProposeRequest),
    /// Answer a shortcut another player proposed (`Sessions::respond_shortcut`).
    RespondShortcut(RespondRequest),
    /// Take back a shortcut this player proposed (`Sessions::cancel_proposal`).
    CancelProposal(CancelProposalRequest),
    PassOn(DecisionId),
    /// Have the agent answer the open decision (`Sessions::delegate`).
    Delegate(DecisionId),
    SetStops(SessionId, StopsSetting),
    Concede(SessionId),
    /// Join the game another player's app hosts, from an invite: its link, a `vellum://j/` link
    /// or the bare code. From then on the host's app plays the game, and this app sends it the
    /// commands of its own seat. The guest's seat shows `name`, or "Player" when it is empty.
    Join {
        invite: String,
        name: String,
    },
    /// Stop dialing the host of a `Join` or `Rejoin` in progress.
    CancelJoin,
    /// Find the implemented card this text names most nearly, for the testing screen's card
    /// field (`vellum_cli::specs::closest`). Only a tools build's session answers it.
    PlaygroundFind(String),
    /// List the playground examples of the card with this name (`vellum_cli::specs::playground`).
    PlaygroundExamples(String),
    /// Start the card's playground variant, ending the game in progress, from the seat of the
    /// player whose action it shows.
    PlaygroundStart {
        card: String,
        variant: String,
    },
    /// Open a room for a game of several human players, hosted by this app.
    OpenRoom(OpenRoom),
    /// Go back to the room or game of the host this app last joined (`last.json`).
    Rejoin {
        name: String,
    },
    /// Resume the hosted game that was left unfinished, with its original invite.
    ResumeRoom,
    /// Before the start of the room this app hosts, play the open seat at this index with the
    /// AI (`true`), or open the AI's seat again (`false`).
    SeatAgent {
        seat: u8,
        agent: bool,
    },
    /// Before the start of the room this app hosts, add a seat: an open one, or one the AI
    /// plays (`agent`). Adding the AI fills the first open seat instead when there is one.
    AddSeat {
        agent: bool,
    },
    /// Before the start of the room this app hosts, remove the seat at this index, closing
    /// its guest's link. A room at its fewest seats keeps the seat, open again.
    RemoveSeat(u8),
    /// Before the start of the room this app hosts or joined, show this name in the player's
    /// own seat. Empty shows as "Player".
    Rename(String),
    /// Start the game of the room this app hosts, once every guest is ready.
    StartRoom,
    /// After the hosted room's game, gather the room again with the same seats and decks.
    PlayAgain,
    /// Let the AI play the seat of this guest of the hosted game until the guest reconnects.
    LetAgentPlay(u8),
    /// During the hosted game, open the seat of this guest, whose app is disconnected, for a
    /// guest on another device. The next guest whose key the room does not know takes the seat.
    ReopenSeat(u8),
    /// As a guest before the start, play the deck with this key from `DECKS`.
    PickDeck(String),
    /// Before the start of the room this app hosts or joined, bring this Attraction deck and these
    /// sticker sheets in place of those the player's deck lists. `None` brings those again.
    PickSupplement(Option<SupplementLists>),
    /// As a guest before the start, say whether this player is ready.
    Ready(bool),
    /// As a guest, leave the room or game this app joined.
    LeaveRoom,
    /// Start (`true`) or stop (`false`) probing past peers in `peers.json` for open rooms.
    WatchLobbies(bool),
}

/// The host setup's choices.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenRoom {
    pub options: MatchOptions,
    /// The selected mode ID. Legacy callers can omit it to infer the mode from the deck.
    pub format: Option<String>,
    /// How many seats the room has.
    pub seats: u8,
    /// The host's deck, by key from `DECKS`.
    pub deck: String,
    /// The host's name. Empty shows as "Player".
    pub name: String,
}

/// The session's answer to a command, including the next prompt or a locked sideboard split
/// for commands that return them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reply {
    Sideboard(SideboardReply),
    Click(Result<ClickReply, SessionError>),
    /// The result of a Choose, Cancel or Undo. A refusal lets the client retry that decision.
    DecisionAction {
        decision: DecisionId,
        result: Result<(), SessionError>,
    },
    Done(Result<(), SessionError>),
    /// Whether a `SessionCommand::Start` began its game, or why the session refused it. The
    /// game's first view follows a start that began.
    Started(Result<(), SessionError>),
    /// The card a `PlaygroundFind` for this text found, if any.
    PlaygroundFound(String, Option<String>),
    /// The examples a `PlaygroundExamples` listed, or why there are none.
    PlaygroundExamples(Result<Card, String>),
    /// The session a `PlaygroundStart` started its game in, or why it did not start.
    PlaygroundStarted(Result<SessionId, String>),
}

/// What the client asks of the platform.
#[derive(Clone, Debug, PartialEq)]
pub enum Request {
    /// Show a native text field over `field`, at `rect` in logical points, holding `text`.
    BeginTextEntry {
        field: ElementId,
        rect: Rect,
        text: String,
        multiline: bool,
        font_size: f32,
    },
    /// Move or restyle the native control without replacing its text or selection.
    UpdateTextEntry {
        field: ElementId,
        rect: Rect,
        multiline: bool,
        font_size: f32,
    },
    EndTextEntry,
    /// Put this text on the platform's clipboard.
    Copy(String),
    /// Read the platform's clipboard and hand its text back as `Input::Paste`.
    Paste,
    /// The bug report has frozen the table: read back the next frame the host draws, which
    /// shows nothing of the report, as the report's picture of the window, and keep the element
    /// tree of that frame beside it. The client keeps drawing that frame unchanged until the
    /// picture has been taken (`screens::BugStage::Capturing`).
    FreezeFrame,
    /// Save a bug report saying `description` about `region`, in logical points of the
    /// selection window. Include the picture and tree `FreezeFrame` took, and flag an AI play
    /// when `ai` is true. The host answers with `Input::BugSaved`.
    SaveBug {
        description: String,
        ai: bool,
        region: Rect,
        window: Size,
    },
    /// Offer the file at `path` to the platform's share sheet.
    Share {
        path: PathBuf,
    },
    /// Offer this text, such as an invite link, to the platform's share sheet. A phone opens its
    /// share sheet with the text; a desktop has none and copies the text to the clipboard.
    ShareText(String),
    Haptic(Haptic),
    OpenUrl(String),
    /// Save the player's settings, to be handed back as `Input::Settings` at the next start.
    SaveSettings(Settings),
    /// Play this music from now on, or none. Sent each time the music the screen calls for
    /// changes (`screens::music`).
    Music(Option<Music>),
    /// Play music and sound effects at these levels, from 0 to 100, or none at all if `muted`.
    /// The master level multiplies the music's and the effects'.
    Audio {
        master: u8,
        music: u8,
        effects: u8,
        muted: bool,
    },
    /// Quit the app.
    Quit,
    /// The player confirmed removal in About. Close the client before uninstalling.
    Uninstall,
    /// Replay the recording `name` from its start as `seat` sees it, in place of whatever
    /// feeds the client now, as the app's `--fixture` does. Sent from the testing screen, which
    /// only a tools build reaches.
    Replay {
        name: String,
        seat: Side,
    },
    /// A desktop host loads the library built from this commit, or this one again (`Reload`).
    SwapLibrary(String),
    /// A reason starts the replacement in recovery mode without the current screen.
    Reload(Option<&'static str>),
    /// Show the mouse pointer in this shape from now on. Sent when the shape changes, and only
    /// by a desktop client: a phone has no pointer.
    SetCursor(Cursor),
    /// Bounce the dock icon or flash the taskbar button once, since a prompt is waiting for the
    /// player's answer while the window has no focus.
    Attention,
    /// Submit a command line from the debug console overlay to `ConsoleService` without blocking
    /// the frame thread. The host answers with `Input::ConsoleReply`.
    ConsoleRun(String),
    /// Save the debug console's command history (`console_history.txt`) in the data folder.
    ConsoleSaveHistory(String),
    /// Switch the next launch version in `current.json` to `"previous"` or `"seed"` (desktop only).
    UseVersion(String),
    /// Switch now to the newer version the updater has ready, as the start screen would at its
    /// next safe moment, because the player pressed Update on a refused join.
    UpdateNow,
}

/// The shape of the mouse pointer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Cursor {
    #[default]
    Default,
    /// The I-beam over a text field.
    Text,
}

/// How strong a haptic tap is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Haptic {
    Light,
    Medium,
}
