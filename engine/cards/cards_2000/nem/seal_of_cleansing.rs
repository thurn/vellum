// Generated from the card store by `just card header`: notes go below the end marker.
//! Seal of Cleansing {1}{W}
//! Enchantment
//!
//! Sacrifice this enchantment: Destroy target artifact or enchantment.
// End of the generated card header.
// Phase draft 2efb377f7843: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
