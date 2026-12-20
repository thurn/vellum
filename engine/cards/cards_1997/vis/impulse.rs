// Generated from the card store by `just card header`: notes go below the end marker.
//! Impulse {1}{U}
//! Instant
//!
//! Look at the top four cards of your library. Put one of them into your hand and the rest on the
//! bottom of your library in any order.
// End of the generated card header.
// Phase draft 6d73a2132ccd: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Impulse
    .abilities(&[Ability::spell().effect(&dig(you(), 4, taken_into_hand(1), LibraryOrder::Any))])
    .card();
