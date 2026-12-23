//! The host's answer to a peer's search for open games.

use vellum_protocol::multiplayer::{LobbySummary, RoomState};

use super::Shared;
use super::room::Player;

/// The room summary this host answers a [`Message::Probe`] with, or `None` when the wire
/// differs, the caller is not in this install's `peers.json`, or the room is not gathering
/// with an open seat.
pub(super) fn probe_summary(
    shared: &Shared,
    wire: &str,
    key: Option<[u8; 32]>,
) -> Option<LobbySummary> {
    if wire != vellum_protocol::WIRE_HASH {
        return None;
    }
    let key = key?;
    let data = shared.data.as_deref()?;
    if !crate::multiplayer::peers::Peers::load(data).contains(&key) {
        return None;
    }
    let state = shared.lock();
    if state.room.state() != RoomState::Gathering {
        return None;
    }
    let open = state
        .room
        .seats
        .iter()
        .filter(|place| matches!(place.player, Player::Open))
        .count();
    if open == 0 {
        return None;
    }
    let host = match state.room.seats.first().map(|place| &place.player) {
        Some(Player::Host { name }) => name.clone(),
        _ => String::new(),
    };
    Some(LobbySummary {
        host,
        format: state.room.format.clone(),
        open_seats: u8::try_from(open).unwrap_or(u8::MAX),
        seats: u8::try_from(state.room.seats.len()).unwrap_or(u8::MAX),
    })
}
