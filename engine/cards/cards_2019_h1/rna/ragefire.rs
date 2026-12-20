// Generated from the card store by `just card header`: notes go below the end marker.
//! Ragefire {1}{R}
//! Sorcery
//!
//! Ragefire deals 3 damage to target creature.
// End of the generated card header.
// Phase draft 9e0d7324819d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Ragefire
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(3),
        })])
    .card();
