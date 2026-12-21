// Generated from the card store by `just card header`: notes go below the end marker.
//! Capashen Unicorn {1}{W}
//! Creature — Unicorn, 1/2
//!
//! {1}{W}, {T}, Sacrifice this creature: Destroy target artifact or enchantment.
// End of the generated card header.
// Phase draft 014a1a2d7af6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CapashenUnicorn
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}{W}"),
        &[CostPart::TAP, CostPart::SACRIFICE],
    ))
    .target(&TargetSpec::one(
        TargetKind::Permanent,
        Filter::AnyOf(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Types(Types::ENCHANTMENT),
        ]),
    ))
    .effect(&destroy(target()))])
    .card();
