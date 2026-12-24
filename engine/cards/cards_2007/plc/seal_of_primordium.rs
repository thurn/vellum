// Generated from the card store by `just card header`: notes go below the end marker.
//! Seal of Primordium {1}{G}
//! Enchantment
//!
//! Sacrifice this enchantment: Destroy target artifact or enchantment.
// End of the generated card header.
// Provisional (unread f9e9d81e8d37, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SealOfPrimordium
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::ENCHANTMENT),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
