// Generated from the card store by `just card header`: notes go below the end marker.
//! Sage Aven {3}{U}
//! Creature — Bird Wizard, 1/3
//!
//! Flying (This creature can't be blocked except by creatures with flying or reach.)
//! When this creature enters, look at the top four cards of your library, then put them back in any
//! order.
// End of the generated card header.
// Provisional (unread 17e65fa2c781, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SageAven
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&reorder_top(you(), 4))])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();
