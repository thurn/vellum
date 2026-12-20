// Generated from the card store by `just card header`: notes go below the end marker.
//! Flesh to Dust {3}{B}{B}
//! Instant
//!
//! Destroy target creature. It can't be regenerated.
// End of the generated card header.
// Phase draft d0fc395f145c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FleshToDust
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&destroy_without_regeneration(target()))])
    .card();
