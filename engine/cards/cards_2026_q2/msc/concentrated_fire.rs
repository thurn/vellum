// Generated from the card store by `just card header`: notes go below the end marker.
//! Concentrated Fire {3}{R}
//! Instant
//!
//! Concentrated Fire deals 5 damage to target creature.
// End of the generated card header.
// Phase draft 2e5bae5d4984: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ConcentratedFire
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(5),
        })])
    .card();
