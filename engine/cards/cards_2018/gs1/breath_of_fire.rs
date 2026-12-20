// Generated from the card store by `just card header`: notes go below the end marker.
//! Breath of Fire {1}{R}
//! Instant
//!
//! Breath of Fire deals 2 damage to target creature.
// End of the generated card header.
// Phase draft 7e27cb12816d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BreathOfFire
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(2),
        })])
    .card();
