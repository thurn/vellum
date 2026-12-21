// Generated from the card store by `just card header`: notes go below the end marker.
//! Torch Fiend {1}{R}
//! Creature — Devil, 2/1
//!
//! {R}, Sacrifice this creature: Destroy target artifact.
// End of the generated card header.
// Phase draft 5c53c9dbc7b9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TorchFiend
    .abilities(&[
        Ability::activated(Cost::of(mana("{R}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ARTIFACT),
            ))
            .effect(&destroy(target())),
    ])
    .card();
