// Generated from the card store by `just card header`: notes go below the end marker.
//! Kemba's Skyguard {1}{W}{W}
//! Creature — Cat Knight, 2/2
//!
//! Flying
//! When this creature enters, you gain 2 life.
// End of the generated card header.
// Provisional (unread d03871368a55, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KembasSkyguard
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&gain_life(you(), 2))])
    .card();
