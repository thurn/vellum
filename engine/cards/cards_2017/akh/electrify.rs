// Generated from the card store by `just card header`: notes go below the end marker.
//! Electrify {3}{R}
//! Instant
//!
//! Electrify deals 4 damage to target creature.
// End of the generated card header.
// Phase draft eeed205960bd: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Electrify
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(4),
        })])
    .card();
