// Generated from the card store by `just card header`: notes go below the end marker.
//! Galadhrim Guide {3}{G}
//! Creature — Elf Scout, 3/4
//!
//! When this creature enters, scry 2.
// End of the generated card header.
// Provisional (unread 14469cd887a3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GaladhrimGuide
    .abilities(&[when_enters(&scry(you(), 2))])
    .card();
