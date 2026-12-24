// Generated from the card store by `just card header`: notes go below the end marker.
//! Pendrell Drake {3}{U}
//! Creature — Drake, 2/3
//!
//! Flying
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread b26c2f8577c5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PendrellDrake
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::cycling(mana("{2}"))])
    .card();
