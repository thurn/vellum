// Generated from the card store by `just card header`: notes go below the end marker.
//! Desert Cerodon {5}{R}
//! Creature — Beast, 6/4
//!
//! Cycling {R} ({R}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread fc4d91b96548, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DesertCerodon
    .abilities(&[Ability::cycling(mana("{R}"))])
    .card();
