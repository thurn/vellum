// Generated from the card store by `just card header`: notes go below the end marker.
//! Oxidize {G}
//! Instant
//!
//! Destroy target artifact. It can't be regenerated.
// End of the generated card header.
// Phase draft c60fad2babe8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Oxidize
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ARTIFACT),
        ))
        .effect(&destroy_without_regeneration(target()))])
    .card();
