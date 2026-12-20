// Generated from the card store by `just card header`: notes go below the end marker.
//! Fiery Finish {4}{R}{R}
//! Sorcery
//!
//! Fiery Finish deals 7 damage to target creature.
// End of the generated card header.
// Phase draft 8cddb83a0bae: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FieryFinish
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(7),
        })])
    .card();
