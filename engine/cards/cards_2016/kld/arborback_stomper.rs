// Generated from the card store by `just card header`: notes go below the end marker.
//! Arborback Stomper {3}{G}{G}
//! Creature — Beast, 5/4
//!
//! Trample
//! When this creature enters, you gain 5 life.
// End of the generated card header.
// Provisional (unread 7162d557c294, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArborbackStomper
    .keywords(Keywords::TRAMPLE)
    .abilities(&[when_enters(&gain_life(you(), 5))])
    .card();
