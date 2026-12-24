// Generated from the card store by `just card header`: notes go below the end marker.
//! Sylvan Brushstrider {2}{G}
//! Creature — Beast, 3/2
//!
//! When this creature enters, you gain 2 life.
// End of the generated card header.
// Provisional (unread 802f34ee297c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SylvanBrushstrider
    .abilities(&[when_enters(&gain_life(you(), 2))])
    .card();
