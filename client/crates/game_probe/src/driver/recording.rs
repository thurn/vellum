//! The events that control recording playback.

use vellum_protocol::GameUpdate;
use vellum_protocol::protocol::Status;

/// The event that a recording made with no engine, such as a screen's, holds to put the client
/// on a screen or open a sheet over it before its first view. Its payload is the name of the
/// screen or the sheet (`Screen::name`, `Sheet::name`).
pub const OPEN: &str = "vellum-client-open";

/// The event that a recording made with no engine, such as the testing screen's, holds to give
/// the client the names of the recordings a tools build lists (`Input::Recordings`). Its
/// payload is an array of the names.
pub const RECORDINGS: &str = "vellum-client-recordings";

/// The event that a story holds to give the client a failure (`Input::Failure`) once its
/// screen is shown. Its payload is the failure's name (`Failure::name`).
pub const FAILURE: &str = "vellum-client-failure";

/// The event that a story holds to start the client from the state a previous version of the
/// library handed over when the app updated itself while it ran (`Client::apply_handoff`). Its
/// payload is the handoff's JSON object.
pub const HANDOFF: &str = "vellum-client-handoff";

/// The event that a story holds to tell the client about an update of the app once its screen
/// is shown: the payload `"updating"` is `Input::Updating(true)`, `"ready"` is
/// `Input::UpdateReady(true)` (a newer version is downloaded), and `{"updated": 412}` is
/// `Input::Updated(412)`. `{"version": 7}` is `Input::Version(7)`, the number shown alone.
pub const UPDATE: &str = "vellum-client-update";

/// The event that a story holds to tell the client that a quit game can be continued
/// (`Input::SavedGame`), so that the main menu shows Continue. Its payload says what Continue goes
/// back to: `"hosted"` is the hosted room, `{"joined": "<host>"}` the game joined from that host,
/// and anything else, such as `true`, a single-player save.
pub const SAVED_GAME: &str = "vellum-client-saved-game";

/// The event that a story holds to give the Multiplayer page its offers (`Input::Multiplayer`).
/// Its payload is an object with an optional `rejoin`, the name of the host of the game last
/// joined, and an optional `resumable`, whether a hosted game was left unfinished.
pub const MULTIPLAYER: &str = "vellum-client-multiplayer";

/// A discovery update for the Multiplayer page (`Input::Lobbies`), as an array of lobby offers.
pub const LOBBIES: &str = "vellum-client-lobbies";

/// The connections of a multiplayer game (`Input::Links`), as an array of `PeerLink`s.
pub const LINKS: &str = "vellum-client-links";

/// The event that a story holds to give the client the room of a game played with other
/// people's apps (`Input::Room`), as the host sends it. Its payload is the `RoomView`.
pub const ROOM: &str = "vellum-client-room";

/// The Attractions and decks that a story's start screen offers an Attraction deck and sticker
/// sheets with (`Input::Supplements`), as the session sends them. Its payload is an object of
/// `attractions`, each an `id` such as `unf:200a`, a `name` and the numbers `lit` up on it, with an optional
/// `decks`, what each deck lists by its key, and an optional `limited`, the IDs of limited modes.
pub const SUPPLEMENTS: &str = "vellum-client-supplements";

/// A story's startup value for Colourblind indicators, as a JSON boolean.
pub const COLOURBLIND: &str = "vellum-client-colourblind";

/// A story's saved AI effort levels, as a JSON object with an optional `own` (the level the
/// player chose, `Settings::effort`) and an optional `calibrated` (the level calibration
/// measured, `Settings::calibrated_effort`), each from 5 to 100.
pub const EFFORT: &str = "vellum-client-effort";

/// The event that a recording holds just before a view the session sent while the client was
/// still playing the scripts before it, as live play does when an Undo or the opponent changes
/// the game in the middle of an animation. Its payload is how many milliseconds after the view
/// before it this view arrives. The replay driver gives the view then, whether or not the table
/// has rested, and never in the same batch as the view before it.
pub const ARRIVE: &str = "vellum-client-arrive";

/// Whether the session follows `update` with its next view unasked, because the game plays on
/// without the viewer, as the fixture transport's `playsOn` says.
#[must_use]
pub fn plays_on(update: &GameUpdate) -> bool {
    matches!(
        update.view.status,
        Status::Thinking | Status::WaitingForHuman | Status::Playing
    )
}
