// Generated from the card store by `just card header`: notes go below the end marker.
//! Welding Jar {0}
//! Artifact
//!
//! Sacrifice this artifact: Regenerate target artifact.
// End of the generated card header.
// Phase draft 65152ab45c90: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WeldingJar
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ARTIFACT),
        ))
        .effect(&regenerate(target()))])
    .card();
