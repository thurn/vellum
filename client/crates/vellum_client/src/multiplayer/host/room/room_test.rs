//! The room while its game starts: seats hold still, and a failed start puts them back.

use super::*;

const DECK: &str = "dimir-hogaak";

/// A room of three with a ready guest (key 1) in seat 1, and seat 2 open.
fn room() -> Room {
    let mut room = Room::open(None, 3, DECK, "Ada", "host.key".into()).unwrap();
    assert_eq!(room.admit(Key([1; 32]), "Bo"), Ok(1));
    assert!(room.pick_deck(1, DECK));
    assert!(room.ready(1, true));
    room
}

#[test]
fn a_guest_cannot_leave_or_change_while_the_game_starts() {
    let mut room = room();
    assert!(room.start(7).is_some());
    assert_eq!(room.state(), RoomState::Gathering);
    assert!(!room.vacate(1));
    assert!(!room.pick_deck(1, DECK));
    assert!(!room.ready(1, false));
    assert!(!room.set_agent(2, false));
    assert_eq!(room.seat_of(Key([1; 32])), Some(1));
    // The seated key reconnects; any other is refused.
    assert_eq!(room.admit(Key([1; 32]), "Bo"), Ok(1));
    assert_eq!(room.admit(Key([2; 32]), "Cy"), Err(Refusal::Started));
    room.begun();
    room.session = Some(SessionId(1));
    assert_eq!(room.admit(Key([1; 32]), "Bo"), Ok(1));
}

#[test]
fn a_failed_start_opens_the_seats_it_gave_to_the_ai() {
    let mut room = room();
    let before = room.clone();
    assert!(room.start(7).is_some());
    assert_eq!(room.seats[2].player, Player::Agent);
    room.unstart();
    assert_eq!(room, before);
    assert!(room.vacate(1));
}
