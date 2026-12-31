// Generated from the card store by `just card header`: notes go below the end marker.
//! Line Cutter {3}{B}
//! Creature — Human Rogue Guest, 3/4
//!
//! When this creature enters, roll to visit your Attractions.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LineCutter
    .abilities(&[when_enters(&Effect::roll_to_visit(you()))])
    .card();
