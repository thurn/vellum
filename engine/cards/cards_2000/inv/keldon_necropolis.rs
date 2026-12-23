// Generated from the card store by `just card header`: notes go below the end marker.
//! Keldon Necropolis
//! Legendary Land
//!
//! {T}: Add {C}.
//! {4}{R}, {T}, Sacrifice a creature: Keldon Necropolis deals 2 damage to any target.
// End of the generated card header.
// Phase draft ca57787c62fb: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KeldonNecropolis
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(
            mana("{4}{R}"),
            &[
                CostPart::TAP,
                CostPart::sacrifice(Filter::Types(Types::CREATURE)),
            ],
        ))
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(2)),
    ])
    .card();
