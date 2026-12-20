// Generated from the card store by `just card header`: notes go below the end marker.
//! Anticipate {1}{U}
//! Instant
//!
//! Look at the top three cards of your library. Put one of them into your hand and the rest on the
//! bottom of your library in any order.
// End of the generated card header.
// Phase draft 33d64b7b13b5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Anticipate
    .abilities(&[Ability::spell().effect(&dig(you(), 3, taken_into_hand(1), LibraryOrder::Any))])
    .card();
