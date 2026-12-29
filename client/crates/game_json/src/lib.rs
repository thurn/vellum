//! Reads and writes the protocol's values as JSON for the client's recordings and stories.
//!
//! The readers that serde derives are generic, so Rust compiles them in the crate that calls
//! them, not in the crate that declares the type. For a whole view that is most of a crate's
//! machine code: it was 80% of `game_probe` and half of `app_client`, compiled again after
//! every edit to either crate or to a toolkit crate below them. Each function here names one
//! type, so its reader is compiled once, in this crate, which only an edit to the protocol
//! compiles again. A crate that calls `serde_json` on a protocol type itself brings the whole
//! reader back, so add a function here instead.

use serde::Deserialize;
use serde_json::{Error, Value};
use vellum_protocol::card_records::CardRecords;
use vellum_protocol::ipc::FixtureMessage;
use vellum_protocol::multiplayer::{LobbyOffer, RoomView};
use vellum_protocol::prompt::ClickReply;
use vellum_protocol::protocol::{
    CardHandling, DecisionView, ObjectView, StackItem, Status, TransferView,
};
use vellum_protocol::script::Script;
use vellum_protocol::{AgentView, GameUpdate, PlayerView};

/// Declares a reader of each type from a JSON value, which it borrows.
macro_rules! from_values {
    ($($(#[$doc:meta])* $name:ident -> $read:ty;)*) => {
        $(
            $(#[$doc])*
            ///
            /// # Errors
            ///
            /// When the value does not hold one.
            pub fn $name(value: &Value) -> Result<$read, Error> {
                <$read>::deserialize(value)
            }
        )*
    };
}

from_values! {
    /// Reads the payload of a `game-update` event.
    game_update -> GameUpdate;
    /// Reads the answer to a `click` command.
    click_reply -> ClickReply;
    /// Reads the answer to a `list_agents` command.
    agents -> Vec<AgentView>;
    /// Reads the answer to a `card_records` command.
    card_records -> CardRecords;
    /// Reads one object of a view.
    object -> ObjectView;
    /// Reads the games other players offer to join.
    lobbies -> Vec<LobbyOffer>;
    /// Reads the payload of a room event.
    room -> RoomView;
    /// Reads the room that an answer to a join holds, or `null` for none.
    joined_room -> Option<RoomView>;
}

/// Declares a reader of each type from JSON text. The errors name the line and column.
macro_rules! from_text {
    ($($(#[$doc:meta])* $name:ident -> $read:ty;)*) => {
        $(
            $(#[$doc])*
            ///
            /// # Errors
            ///
            /// When the text is not JSON or does not hold one.
            pub fn $name(text: &str) -> Result<$read, Error> {
                serde_json::from_str(text)
            }
        )*
    };
}

from_text! {
    /// Reads one recorded message.
    message_text -> FixtureMessage;
    /// Reads the decision a player faces.
    decision_text -> DecisionView;
    /// Reads which cards the opponent is handling.
    handling_text -> CardHandling;
    /// Reads what the game is doing.
    status_text -> Status;
    /// Reads the cards whose owner a finished game changed.
    settlement_text -> Vec<TransferView>;
    /// Reads the match attached to the last view of a table story.
    match_text -> vellum_protocol::match_play::MatchView;
    /// Reads one item on the stack.
    stack_item_text -> StackItem;
    /// Reads the script that animates one view into the next.
    script_text -> Script;
}

/// Writes a view as indented JSON.
///
/// # Errors
///
/// When the view does not serialize, which no view does.
pub fn view_pretty(view: &PlayerView) -> Result<String, Error> {
    serde_json::to_string_pretty(view)
}
