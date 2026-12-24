// Generated from the card store by `just card header`: notes go below the end marker.
//! Molten Nursery {2}{R}
//! Enchantment
//!
//! Devoid (This card has no color.)
//! Whenever you cast a colorless spell, this enchantment deals 1 damage to any target.
// End of the generated card header.
// Provisional (unread 250a3f7d7eb4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoltenNursery
    .keywords(Keywords::DEVOID)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Colorless))
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(1)),
    ])
    .card();
