// Generated from the card store by `just card header`: notes go below the end marker.
//! Orcish Vandal {1}{R}
//! Creature — Orc Warrior, 1/1
//!
//! {T}, Sacrifice an artifact: This creature deals 2 damage to any target.
// End of the generated card header.
// Provisional (unread 7c6b390947b2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OrcishVandal
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::sacrifice(Filter::Types(Types::ARTIFACT)),
    ]))
    .target(&TargetSpec::any_target())
    .effect(&deal_damage_to_any_target(2))])
    .card();
