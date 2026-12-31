// Generated from the card store by `just card header`: notes go below the end marker.
//! Ticketomaton {3}
//! Artifact Creature — Robot, 2/2
//!
//! When Ticketomaton enters, you get {TK}, then you may put a sticker on a nonland permanent you
//! own.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Ticketomaton
    .abilities(&[when_enters(&sequence(&[
        add_player_counters(you(), CounterKind::Ticket, 1),
        may_put_sticker(nonland_permanent_you_own()),
    ]))])
    .card();
