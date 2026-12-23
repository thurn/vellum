// Generated from the card store by `just card header`: notes go below the end marker.
//! Bilbo's Deadly Slice {1}{B}{B}
//! Instant
//!
//! Destroy target creature.
// End of the generated card header.
// Phase draft 1a7a87ba8bf1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BilbosDeadlySlice
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&destroy(target()))])
    .card();
