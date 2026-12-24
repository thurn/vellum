// Generated from the card store by `just card header`: notes go below the end marker.
//! Orcish Bloodpainter {2}{R}
//! Creature — Orc Shaman, 2/1
//!
//! {T}, Sacrifice a creature: This creature deals 1 damage to any target.
// End of the generated card header.
// Provisional (unread ee825549103d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OrcishBloodpainter
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::sacrifice(Filter::Types(Types::CREATURE)),
    ]))
    .target(&TargetSpec::any_target())
    .effect(&deal_damage_to_any_target(1))])
    .card();
