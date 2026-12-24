// Generated from the card store by `just card header`: notes go below the end marker.
//! Yoked Plowbeast {5}{W}{W}
//! Creature — Beast, 5/5
//!
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread 2142ffd21ddf, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::YokedPlowbeast
    .abilities(&[Ability::cycling(mana("{2}"))])
    .card();
