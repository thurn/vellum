// Generated from the card store by `just card header`: notes go below the end marker.
//! Seismic Shudder {1}{R}
//! Instant
//!
//! Seismic Shudder deals 1 damage to each creature without flying.
// End of the generated card header.
// Phase draft 0fc77d77bce2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeismicShudder
    .abilities(&[Ability::spell().effect(&Effect::DealDamage {
        to: Recipients::Permanents(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::Keywords(Keywords::FLYING)),
        ]))),
        amount: Amount::Fixed(1),
    })])
    .card();
