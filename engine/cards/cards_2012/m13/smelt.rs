// Generated from the card store by `just card header`: notes go below the end marker.
//! Smelt {R}
//! Instant
//!
//! Destroy target artifact.
// End of the generated card header.
// Phase draft dba5d8331cf4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Smelt
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ARTIFACT),
        ))
        .effect(&destroy(target()))])
    .card();
