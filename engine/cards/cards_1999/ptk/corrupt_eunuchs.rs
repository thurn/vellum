// Generated from the card store by `just card header`: notes go below the end marker.
//! Corrupt Eunuchs {3}{R}
//! Creature — Human Advisor, 2/2
//!
//! When this creature enters, it deals 2 damage to target creature.
// End of the generated card header.
// Phase draft 95eaeab6d4c9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CorruptEunuchs
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::creature())
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(2),
        })])
    .card();
