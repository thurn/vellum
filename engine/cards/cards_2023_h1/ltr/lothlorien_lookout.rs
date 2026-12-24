// Generated from the card store by `just card header`: notes go below the end marker.
//! Lothlórien Lookout {1}{G}
//! Creature — Elf Scout, 1/3
//!
//! Whenever this creature attacks, scry 1.
// End of the generated card header.
// Provisional (unread fc9502682c57, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LothlorienLookout
    .abilities(&[whenever_attacks(&scry(you(), 1))])
    .card();
