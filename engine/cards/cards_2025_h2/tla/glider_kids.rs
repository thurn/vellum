// Generated from the card store by `just card header`: notes go below the end marker.
//! Glider Kids {2}{W}
//! Creature — Human Pilot Ally, 2/3
//!
//! Flying
//! When this creature enters, scry 1. (Look at the top card of your library. You may put it on the
//! bottom.)
// End of the generated card header.
// Provisional (unread 19daee46b0b9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GliderKids
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&scry(you(), 1))])
    .card();
