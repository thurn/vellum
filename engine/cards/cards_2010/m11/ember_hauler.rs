// Generated from the card store by `just card header`: notes go below the end marker.
//! Ember Hauler {R}{R}
//! Creature — Goblin, 2/2
//!
//! {1}, Sacrifice this creature: It deals 2 damage to any target.
// End of the generated card header.
// Phase draft 5f8d8eaeb5f9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EmberHauler
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(2)),
    ])
    .card();
