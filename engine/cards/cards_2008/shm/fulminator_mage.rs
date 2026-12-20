// Generated from the card store by `just card header`: notes go below the end marker.
//! Fulminator Mage {1}{B/R}{B/R}
//! Creature — Elemental Shaman, 2/2
//!
//! Sacrifice this creature: Destroy target nonbasic land.
// End of the generated card header.
// Phase draft d1e56203385a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FulminatorMage
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Not(&Filter::Supertypes(Supertypes::BASIC)),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
