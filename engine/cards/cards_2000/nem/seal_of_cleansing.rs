// Generated from the card store by `just card header`: notes go below the end marker.
//! Seal of Cleansing {1}{W}
//! Enchantment
//!
//! Sacrifice this enchantment: Destroy target artifact or enchantment.
// End of the generated card header.
// Provisional (unread 2efb377f7843, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SealOfCleansing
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
