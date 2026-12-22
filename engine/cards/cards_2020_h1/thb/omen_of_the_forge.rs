// Generated from the card store by `just card header`: notes go below the end marker.
//! Omen of the Forge {1}{R}
//! Enchantment
//!
//! Flash
//! When this enchantment enters, it deals 2 damage to any target.
//! {2}{R}, Sacrifice this enchantment: Scry 2.
// End of the generated card header.
// Phase draft 2799cc694f4e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OmenOfTheForge
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(2)),
        Ability::activated(Cost::of(mana("{2}{R}"), &[CostPart::SACRIFICE]))
            .effect(&scry(you(), 2)),
    ])
    .card();
