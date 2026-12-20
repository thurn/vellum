// Generated from the card store by `just card header`: notes go below the end marker.
//! Bogardan Firefiend {2}{R}
//! Creature — Elemental Spirit, 2/1
//!
//! When this creature dies, it deals 2 damage to target creature.
// End of the generated card header.
// Phase draft 040ad39aefa6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BogardanFirefiend
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::creature())
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(2),
        })])
    .card();
