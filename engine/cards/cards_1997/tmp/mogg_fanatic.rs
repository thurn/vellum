// Generated from the card store by `just card header`: notes go below the end marker.
//! Mogg Fanatic {R}
//! Creature — Goblin, 1/1
//!
//! Sacrifice this creature: It deals 1 damage to any target.
// End of the generated card header.
// Provisional (unread b2cab58e9219, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoggFanatic
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1))])
    .card();
