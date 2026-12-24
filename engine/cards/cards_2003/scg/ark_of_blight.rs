// Generated from the card store by `just card header`: notes go below the end marker.
//! Ark of Blight {2}
//! Artifact
//!
//! {3}, {T}, Sacrifice this artifact: Destroy target land.
// End of the generated card header.
// Provisional (unread b58f9cf3bcbf, rulings, ui): `just set debt` says what is left to settle.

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
