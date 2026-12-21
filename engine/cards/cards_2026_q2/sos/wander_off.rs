// Generated from the card store by `just card header`: notes go below the end marker.
//! Wander Off {3}{B}
//! Instant
//!
//! Exile target creature.
// End of the generated card header.
// Phase draft e96e1e6e0f9a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WanderOff
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&exile(target()))])
    .card();
