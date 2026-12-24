// Generated from the card store by `just card header`: notes go below the end marker.
//! Nezumi Informant {1}{B}
//! Creature — Rat Rogue, 1/1
//!
//! When this creature enters, each opponent discards a card.
// End of the generated card header.
// Provisional (unread 43f229efc431, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NezumiInformant
    .abilities(&[when_enters(&discard(each_opponent(), 1))])
    .card();
