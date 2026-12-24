// Generated from the card store by `just card header`: notes go below the end marker.
//! Angel of Mercy {4}{W}
//! Creature — Angel, 3/3
//!
//! Flying
//! When this creature enters, you gain 3 life.
// End of the generated card header.
// Provisional (unread 2939a5e2f628, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AngelOfMercy
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&gain_life(you(), 3))])
    .card();
