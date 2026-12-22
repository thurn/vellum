// Generated from the card store by `just card header`: notes go below the end marker.
//! Reckless Assault {2}{B}{R}
//! Enchantment
//!
//! {1}, Pay 2 life: This enchantment deals 1 damage to any target.
// End of the generated card header.
// Phase draft 9a889e7d05d0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RecklessAssault
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::Life(2)]))
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(1)),
    ])
    .card();
