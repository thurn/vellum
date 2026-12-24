// Generated from the card store by `just card header`: notes go below the end marker.
//! Barkhide Mauler {4}{G}
//! Creature — Beast, 4/4
//!
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread 0b3d2ea34c63, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BarkhideMauler
    .abilities(&[Ability::cycling(mana("{2}"))])
    .card();
