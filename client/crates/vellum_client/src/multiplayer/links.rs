//! The connections that Developer Settings lists (`Input::Links`).

use app_client::PeerLink;
use vellum_link::{PeerInfo, Route};

/// The connection to `player`'s app, as the transport and its heartbeats last saw it.
pub(super) fn peer_link(player: &str, peer: &PeerInfo) -> PeerLink {
    PeerLink {
        player: player.to_owned(),
        relayed: peer.route == Route::Relayed,
        round_trip_ms: peer
            .round_trip
            .map(|trip| u32::try_from(trip.as_millis()).unwrap_or(u32::MAX)),
    }
}
