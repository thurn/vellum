// Generated from the card store by `just card header`: notes go below the end marker.
//! Reckless Reveler {1}{R}
//! Creature — Satyr, 2/1
//!
//! {R}, Sacrifice this creature: Destroy target artifact.
// End of the generated card header.
// Phase draft 9b52b4a6d77c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RecklessReveler
    .abilities(&[
        Ability::activated(Cost::of(mana("{R}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ARTIFACT),
            ))
            .effect(&destroy(target())),
    ])
    .card();
