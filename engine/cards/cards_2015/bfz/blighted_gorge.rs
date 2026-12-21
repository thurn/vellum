// Generated from the card store by `just card header`: notes go below the end marker.
//! Blighted Gorge
//! Land
//!
//! {T}: Add {C}.
//! {4}{R}, {T}, Sacrifice this land: It deals 2 damage to any target.
// End of the generated card header.
// Phase draft ab831fab4362: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlightedGorge
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(
            mana("{4}{R}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(2)),
    ])
    .card();
