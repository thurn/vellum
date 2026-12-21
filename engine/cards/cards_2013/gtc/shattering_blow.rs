// Generated from the card store by `just card header`: notes go below the end marker.
//! Shattering Blow {1}{R/W}
//! Instant
//!
//! Exile target artifact.
// End of the generated card header.
// Phase draft d4e048eab9a5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShatteringBlow
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ARTIFACT),
        ))
        .effect(&exile(target()))])
    .card();
