// Generated from the card store by `just card header`: notes go below the end marker.
//! Hundroog {6}{G}
//! Creature — Beast, 4/7
//!
//! Cycling {3} ({3}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread 7d4296c933c2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Hundroog
    .abilities(&[Ability::cycling(mana("{3}"))])
    .card();
