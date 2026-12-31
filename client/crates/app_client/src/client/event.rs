//! Events the host hands to the client.

use vellum_protocol::card_records::CardRecords;
use vellum_protocol::multiplayer::{LobbyOffer, RoomView};
use vellum_protocol::{AgentView, GameUpdate, SessionId};

use std::sync::Arc;

use app_screens::links::PeerLink;

use crate::command::Reply;
use crate::settings::Settings;
use kit_base::data::Data;

/// Where a join in progress stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JoinState {
    /// The app is dialing the host.
    Connecting,
    Failed(JoinFailure),
    /// `SessionCommand::CancelJoin` stopped the dial.
    Cancelled,
}

/// Why a join failed without the host refusing it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JoinFailure {
    /// The invite does not parse, or there is no saved game to rejoin.
    BadInvite,
    /// The app reached no relay.
    Offline,
    /// The app reached a relay, but the host never welcomed it.
    NoAnswer,
}

/// One thing that has happened, passed to `Client::handle`.
#[derive(Clone, Debug, PartialEq)]
pub enum Input {
    /// Validated tuning data from the host.
    Data(Arc<Data>),
    /// Something failed that the player is told about with the failure notice.
    Failure(super::Failure),
    /// The host could not validate an edit. The last valid tuning remains active.
    DataError(String),
    /// A view from the session, boxed because it is far larger than every other input.
    Update(Box<GameUpdate>),
    /// The card store's records of every card and token the match can show, from which the
    /// client makes the match's list of faces (`Client::faces`) when the match loads. Boxed
    /// because it is far larger than every other input.
    Cards(Box<CardRecords>),
    /// Card records discovered during an ongoing match (such as a card a multiplayer guest
    /// just drew or saw revealed). Appended to the existing face list without replacing it, so
    /// already-uploaded faces keep their layers and never revert to placeholders.
    MoreCards(Box<CardRecords>),
    Device(kit_ui::input::Input),
    /// The session's answer to a `SessionCommand`.
    Reply(Reply),
    /// Whether an update of the app is on its way: the updater is downloading a newer version, or
    /// has one ready that the app is about to switch to. The start screen shows a turning
    /// spinner with "Updating" in their corner while it is. Only a build that can update
    /// itself sends it.
    Updating(bool),
    /// Whether the updater has a newer version downloaded and ready to switch to
    /// (`vellum_update::Signals::ready`). A join refused for another version offers Update
    /// while it has.
    UpdateReady(bool),
    /// The app has just switched to a newer version of itself, whose release number (the update
    /// manifest's serial) is this. The start screen says so for ten seconds.
    Updated(u64),
    /// A newer release is available through an external installer (such as `AltStore` Classic or
    /// `SideStore`) at this URL, or `None` when none is available. The main menu shows an
    /// "Update available" link that opens it.
    UpdateAvailable(Option<String>),
    /// The release number (the update manifest's serial) of the version that is running, which
    /// only a build that can update itself sends. The start screen shows it as "v412"
    /// in its corner while no update notice does.
    Version(u64),
    /// The player's saved settings, which the host hands over at startup.
    Settings(Settings),
    /// Search calibration chose a default effort for this processor and core count.
    Calibrated {
        level: u8,
        brand: String,
        cores: u32,
    },
    /// The main menu offers Continue, which goes back to this: the newest unfinished saved game
    /// the host did not resume at launch because the player quit the desktop app on purpose
    /// (`SessionCommand::Resume`), the hosted room (`SessionCommand::ResumeRoom`) or the joined
    /// game (`SessionCommand::Rejoin`), whichever the player left last.
    SavedGame(app_screens::screens::start::Continuable),
    /// What the Multiplayer page offers besides hosting and joining: the host the last joined game
    /// had, which Rejoin names, and whether a hosted game was left unfinished, which Resume resumes.
    Multiplayer {
        rejoin: Option<String>,
        resumable: bool,
    },
    /// Open rooms discovered by probing past peers in `peers.json`.
    Lobbies(Vec<LobbyOffer>),
    /// The connections to the other players' apps in a multiplayer game, sent when one opens,
    /// closes or changes and after each round trip measured. Empty when there are none.
    Links(Vec<PeerLink>),
    /// A `vellum://j/<code>` link the operating system opened the app with. The client shows
    /// the Multiplayer page with the code in its Join game field, unless a game is on screen.
    Invite(String),
    /// The agents a person may play, in the order they are offered (`vellum_session::agents`).
    /// The client shows the start screen when they arrive before any view of a game.
    Agents(Vec<AgentView>),
    /// The names of the recordings the testing screen lists, sorted. Only a tools build of the
    /// app sends it, so a release build's client has no testing screen to go to.
    Recordings(Vec<String>),
    /// Whether the host's telemetry has anywhere to send to. The client asks the Analytics
    /// question only once it has been told that it has; a build made without destinations
    /// never says so.
    Telemetry(bool),
    /// The story catalog supplied by the host.
    Stories(Arc<[crate::stories::Source]>),
    /// The bug report asked for with `Request::SaveBug` was written, or why it was not.
    BugSaved(Result<(), String>),
    /// The game of this session stopped because its thread panicked, and the session forgot it.
    GameStopped(SessionId),
    /// A session started in the session thread, before its first view is emitted: `game` is the
    /// replay file's stem when the session writes one, and `resumed` is true when an existing
    /// game was resumed rather than started fresh.
    GameStarted {
        session: SessionId,
        game: Option<String>,
        resumed: bool,
    },
    /// The AI made a decision in the game of `session`, thinking for `think_ms` milliseconds
    /// with the time the animation throttle was on taken out, and answering `wall_ms` after the
    /// decision opened (`vellum_session::ai::AgentMove`). The app measures these per game; the
    /// client ignores them.
    AiMove {
        session: SessionId,
        think_ms: u64,
        wall_ms: u64,
    },
    /// The room of a game with several human players, as this player sees it, whenever it
    /// changes: from the host when this app is a guest, and from this app's own room when it
    /// hosts.
    Room(RoomView),
    /// The Attractions and the decks that the start screen offers an Attraction deck and sticker
    /// sheets with.
    Supplements(std::sync::Arc<app_screens::screens::start::SupplementCatalog>),
    /// How a `SessionCommand::Join` or `SessionCommand::Rejoin` in progress stands. A join
    /// that succeeds sends `Input::Room` instead.
    Joining(JoinState),
    /// Nothing changes. A thread other than the host's sends it to wake a host that sleeps until
    /// an event, so that the host looks at what the thread left for it (`Feed::wake`).
    Nudge,
    /// A command reply from `ConsoleService` for the debug console overlay.
    ConsoleReply(vellum_console::Reply),
    /// Saved debug console history (`console_history.txt`) loaded by the host at startup.
    ConsoleHistory(String),
    /// Available save file names for debug console tab completion (`resume <save>`).
    ConsoleSaves(Vec<String>),
    /// Suggested command shown as ghost text when the debug console opens with an empty line.
    ConsoleSuggestion(Option<String>),
    /// Leaves recovery mode (closes the recovery console banner/suggestion).
    LeaveRecovery,
    /// The console's `resume` found that the newest game is a hosted room's: leaves recovery
    /// mode and sends the session `SessionCommand::ResumeRoom`, which resumes the game with its
    /// room open so that its guests can reconnect.
    ResumeRoom,
    /// Persists and applies safe mode (Baseline tier, muted audio, reduced motion).
    SafeMode(bool),
    /// Draws the table in this gameplay background for the rest of the client session, or with
    /// `None` in the one drawn for the game (the console's `background <name>` and
    /// `background auto`). A background the client's catalog lacks changes nothing.
    ChooseTableScene(Option<kit_base::table_scene::TableScene>),
    /// Resets user settings to defaults and saves them.
    ResetSettings,
    /// Drops held cards, closes sheets/overlays, clears focus, and rebuilds the table.
    UiReset,
}
