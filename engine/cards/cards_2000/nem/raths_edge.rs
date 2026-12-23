// Generated from the card store by `just card header`: notes go below the end marker.
//! Rath's Edge
//! Legendary Land
//!
//! {T}: Add {C}.
//! {4}, {T}, Sacrifice a land: Rath's Edge deals 1 damage to any target.
// End of the generated card header.
// Phase draft c773085bd697: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RathsEdge
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(
            mana("{4}"),
            &[
                CostPart::TAP,
                CostPart::sacrifice(Filter::Types(Types::LAND)),
            ],
        ))
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1)),
    ])
    .card();
