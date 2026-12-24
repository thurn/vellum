// Generated from the card store by `just card header`: notes go below the end marker.
//! Reckless Assault {2}{B}{R}
//! Enchantment
//!
//! {1}, Pay 2 life: This enchantment deals 1 damage to any target.
// End of the generated card header.
// Provisional (unread 9a889e7d05d0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RecklessAssault
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::Life(2)]))
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(1)),
    ])
    .card();
