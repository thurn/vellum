// Generated from the card store by `just card header`: notes go below the end marker.
//! Ark of Blight {2}
//! Artifact
//!
//! {3}, {T}, Sacrifice this artifact: Destroy target land.
// End of the generated card header.
// Phase draft b58f9cf3bcbf: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArkOfBlight
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::LAND),
            ))
            .effect(&destroy(target())),
    ])
    .card();
