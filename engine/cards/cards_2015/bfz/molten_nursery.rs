// Generated from the card store by `just card header`: notes go below the end marker.
//! Molten Nursery {2}{R}
//! Enchantment
//!
//! Devoid (This card has no color.)
//! Whenever you cast a colorless spell, this enchantment deals 1 damage to any target.
// End of the generated card header.
// Phase draft 250a3f7d7eb4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoltenNursery
    .keywords(Keywords::DEVOID)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Colorless))
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(1)),
    ])
    .card();
