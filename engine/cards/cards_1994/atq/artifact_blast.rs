// Generated from the card store by `just card header`: notes go below the end marker.
//! Artifact Blast {R}
//! Instant
//!
//! Counter target artifact spell.
// End of the generated card header.
// Phase draft 8dc4b41d8dd4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArtifactBlast
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::Types(Types::ARTIFACT),
        ))
        .effect(&counter(target()))])
    .card();
