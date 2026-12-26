// Generated from the card store by `just card header`: notes go below the end marker.
//! Heartfire {1}{R}
//! Instant
//!
//! As an additional cost to cast this spell, sacrifice a creature or planeswalker.
//! Heartfire deals 4 damage to any target.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Heartfire
    .additional_cost(&[CostPart::sacrifice(Filter::Types(
        Types::CREATURE.union(Types::PLANESWALKER),
    ))])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(4))])
    .card();
