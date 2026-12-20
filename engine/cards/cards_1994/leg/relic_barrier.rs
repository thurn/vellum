// Generated from the card store by `just card header`: notes go below the end marker.
//! Relic Barrier {2}
//! Artifact
//!
//! {T}: Tap target artifact.
// End of the generated card header.
// Phase draft c33a3520b8b8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RelicBarrier
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ARTIFACT),
        ))
        .effect(&Effect::Tap(target()))])
    .card();
