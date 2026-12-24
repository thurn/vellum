//! The connections of a multiplayer game, as Developer Settings lists them.

use serde::Deserialize;

/// This app's connection to one other player's app.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct PeerLink {
    /// The other player's name.
    pub player: String,
    /// Whether packets cross a relay on the internet, rather than going straight to the other
    /// app.
    pub relayed: bool,
    /// The last round trip measured, in milliseconds.
    pub round_trip_ms: Option<u32>,
}
