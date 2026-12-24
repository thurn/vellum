// Generated from the card store by `just card header`: notes go below the end marker.
//! Dawning Angel {4}{W}
//! Creature — Angel, 3/2
//!
//! Flying
//! When this creature enters, you gain 4 life.
// End of the generated card header.
// Provisional (unread 4899c199977b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DawningAngel
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&gain_life(you(), 4))])
    .card();
