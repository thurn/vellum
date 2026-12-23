// Generated from the card store by `just card header`: notes go below the end marker.
//! Aura Fracture {2}{W}
//! Enchantment
//!
//! Sacrifice a land: Destroy target enchantment.
// End of the generated card header.
// Phase draft 0fd02be0dcdf: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AuraFracture
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Types(
            Types::LAND,
        ))]))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ENCHANTMENT),
        ))
        .effect(&destroy(target())),
    ])
    .card();
