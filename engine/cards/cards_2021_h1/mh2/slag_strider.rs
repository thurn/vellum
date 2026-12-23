// Generated from the card store by `just card header`: notes go below the end marker.
//! Slag Strider {5}{R}{R}
//! Creature — Elemental, 3/3
//!
//! Affinity for artifacts (This spell costs {1} less to cast for each artifact you control.)
//! {1}, Sacrifice an artifact: This creature deals 1 damage to any target.
// End of the generated card header.
// Phase draft fbc18fea688f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SlagStrider
    .abilities(&[
        Ability::affinity(&AFFINITY_FOR_ARTIFACTS),
        Ability::activated(Cost::of(
            mana("{1}"),
            &[CostPart::sacrifice(Filter::Types(Types::ARTIFACT))],
        ))
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1)),
    ])
    .card();
