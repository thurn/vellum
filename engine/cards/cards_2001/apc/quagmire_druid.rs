// Generated from the card store by `just card header`: notes go below the end marker.
//! Quagmire Druid {2}{B}
//! Creature — Zombie Druid, 2/2
//!
//! {G}, {T}, Sacrifice a creature: Destroy target enchantment.
// End of the generated card header.
// Phase draft 448dc1d2408c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::QuagmireDruid
    .abilities(&[Ability::activated(Cost::of(
        mana("{G}"),
        &[
            CostPart::TAP,
            CostPart::sacrifice(Filter::Types(Types::CREATURE)),
        ],
    ))
    .target(&TargetSpec::one(
        TargetKind::Permanent,
        Filter::Types(Types::ENCHANTMENT),
    ))
    .effect(&destroy(target()))])
    .card();
