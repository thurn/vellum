// Generated from the card store by `just card header`: notes go below the end marker.
//! Pteron Ghost {1}{W}
//! Creature — Dinosaur Spirit, 1/1
//!
//! Flying
//! Sacrifice this creature: Regenerate target artifact.
// End of the generated card header.
// Phase draft c59891bfb312: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PteronGhost
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ARTIFACT),
        ))
        .effect(&regenerate(target()))])
    .card();
