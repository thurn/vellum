// Generated from the card store by `just card header`: notes go below the end marker.
//! Fire Imp {2}{R}
//! Creature — Imp, 2/1
//!
//! When this creature enters, it deals 2 damage to target creature.
// End of the generated card header.
// Phase draft 96eecfb0cc08: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FireImp
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::creature())
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(2),
        })])
    .card();
