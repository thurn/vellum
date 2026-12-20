// Generated from the card store by `just card header`: notes go below the end marker.
//! Command the Storm {4}{R}
//! Instant
//!
//! Command the Storm deals 5 damage to target creature.
// End of the generated card header.
// Phase draft 6d29fa466b26: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CommandTheStorm
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(5),
        })])
    .card();
