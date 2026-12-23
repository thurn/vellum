// Generated from the card store by `just card header`: notes go below the end marker.
//! Memory Drain {2}{U}{U}
//! Instant
//!
//! Counter target spell. Scry 2.
// End of the generated card header.
// Phase draft ed51f058ccaf: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MemoryDrain
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&sequence(&[counter(target()), scry(you(), 2)]))])
    .card();
