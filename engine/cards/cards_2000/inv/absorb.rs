// Generated from the card store by `just card header`: notes go below the end marker.
//! Absorb {W}{U}{U}
//! Instant
//!
//! Counter target spell. You gain 3 life.
// End of the generated card header.
// Phase draft 0c2840d4b92b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Absorb
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&sequence(&[counter(target()), gain_life(you(), 3)]))])
    .card();
