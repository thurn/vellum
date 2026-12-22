// Generated from the card store by `just card header`: notes go below the end marker.
//! Universal Solvent {1}
//! Artifact
//!
//! {7}, {T}, Sacrifice this artifact: Destroy target permanent.
// End of the generated card header.
// Phase draft 7321139d183d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UniversalSolvent
    .abilities(&[
        Ability::activated(Cost::of(mana("{7}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
            .effect(&destroy(target())),
    ])
    .card();
