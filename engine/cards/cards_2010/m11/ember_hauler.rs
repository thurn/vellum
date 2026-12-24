// Generated from the card store by `just card header`: notes go below the end marker.
//! Ember Hauler {R}{R}
//! Creature — Goblin, 2/2
//!
//! {1}, Sacrifice this creature: It deals 2 damage to any target.
// End of the generated card header.
// Provisional (unread 5f8d8eaeb5f9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EmberHauler
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(2)),
    ])
    .card();
