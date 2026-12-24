// Generated from the card store by `just card header`: notes go below the end marker.
//! Senate Griffin {2}{W/U}{W/U}
//! Creature — Griffin, 3/2
//!
//! Flying
//! When this creature enters, scry 1.
// End of the generated card header.
// Provisional (unread dff8cc1c8614, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SenateGriffin
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&scry(you(), 1))])
    .card();
