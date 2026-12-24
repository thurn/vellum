// Generated from the card store by `just card header`: notes go below the end marker.
//! Ridge Rannet {5}{R}{R}
//! Creature — Beast, 6/4
//!
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread 1549a3e4eb4a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RidgeRannet
    .abilities(&[Ability::cycling(mana("{2}"))])
    .card();
