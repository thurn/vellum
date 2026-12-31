//! Handles messages received from a seated guest after `Hello`.

use vellum_link::Outbox;
use vellum_protocol::multiplayer::{Message, RoomState};
use vellum_session::Seat;

use super::answer::answer;
use super::room::{Player, Room};
use super::{Flow, Shared, warn};
use crate::multiplayer::peers::Peers;

/// Acts on one message of the guest whose link is numbered `generation`. A message from a
/// link that no longer holds a seat ends it.
pub(super) fn handle(
    shared: &Shared,
    generation: u64,
    message: Message,
    outbox: &Outbox<Message>,
) -> Flow {
    // A change the guest asks for in its own seat, which every guest sees when it is made and
    // which the asking guest is told was not made by the room as it was.
    let change = |change: &dyn Fn(&mut Room, u8) -> bool| {
        let mut state = shared.lock();
        let Some(seat) = state.seat_of_link(generation) else {
            return Flow::Leave;
        };
        if change(&mut state.room, seat) {
            state.broadcast(shared, None);
        } else {
            let _ = outbox.send(&Message::Room(state.view(shared, seat)));
        }
        Flow::Go
    };
    match message {
        Message::PickDeck { deck } => change(&|room, seat| room.pick_deck(seat, &deck)),
        Message::PickSupplement { supplement } => {
            change(&|room, seat| room.pick_supplement(seat, supplement.as_ref()))
        }
        Message::Ready(ready) => change(&|room, seat| room.ready(seat, ready)),
        Message::Rename { name } => {
            let mut state = shared.lock();
            let Some(seat) = state.seat_of_link(generation) else {
                return Flow::Leave;
            };
            if state.room.rename(seat, &name) {
                if let Some(data) = &shared.data
                    && let Player::Guest { key, name } = &state.room.seats[usize::from(seat)].player
                    && let Err(error) = Peers::record(data, key.0, name, None)
                {
                    warn("the peer history could not be saved", &error);
                }
                state.broadcast(shared, None);
            } else {
                let _ = outbox.send(&Message::Room(state.view(shared, seat)));
            }
            Flow::Go
        }
        Message::Leave => {
            let mut state = shared.lock();
            if let Some(seat) = state.seat_of_link(generation)
                && state.room.vacate(seat)
            {
                state.links[usize::from(seat)] = None;
                state.broadcast(shared, None);
            }
            Flow::Leave
        }
        Message::Command { n, command } => {
            let (seat, game) = {
                let state = shared.lock();
                let Some(seat) = state.seat_of_link(generation) else {
                    return Flow::Leave;
                };
                let game = match state.room.state() {
                    RoomState::Playing { session } => Some(session),
                    RoomState::Gathering | RoomState::Over => None,
                };
                (seat, game)
            };
            let reply = answer(
                &shared.sessions,
                Seat::ALL[usize::from(seat)],
                game,
                &command,
            );
            let _ = outbox.send(&Message::Reply { n, reply });
            Flow::Go
        }
        Message::Hello { .. } => Flow::Bad("a guest said Hello twice"),
        Message::Probe { .. } => Flow::Bad("a guest sent Probe after Hello"),
        Message::Lobby(_)
        | Message::Welcome { .. }
        | Message::Refused(_)
        | Message::Room(_)
        | Message::Reply { .. }
        | Message::Update(_)
        | Message::Ping { .. }
        | Message::Pong { .. } => Flow::Bad("a guest sent a message only a host sends"),
    }
}
