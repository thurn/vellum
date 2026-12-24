// Generated from the card store by `just card header`: notes go below the end marker.
//! Pale Rider of Trostad {1}{B}
//! Creature — Spirit, 3/3
//!
//! Skulk (This creature can't be blocked by creatures with greater power.)
//! When this creature enters, discard a card.
// End of the generated card header.
// Provisional (unread 606f06cb4223, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PaleRiderOfTrostad
    .keywords(Keywords::SKULK)
    .abilities(&[when_enters(&discard(you(), 1))])
    .card();
