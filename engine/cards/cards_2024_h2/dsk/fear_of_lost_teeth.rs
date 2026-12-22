// Generated from the card store by `just card header`: notes go below the end marker.
//! Fear of Lost Teeth {B}
//! Enchantment Creature — Nightmare, 1/1
//!
//! When this creature dies, it deals 1 damage to any target and you gain 1 life.
// End of the generated card header.
// Phase draft 8ff58add9451: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FearOfLostTeeth
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            deal_damage_to_any_target(1),
            gain_life(you(), 1),
        ]))])
    .card();
