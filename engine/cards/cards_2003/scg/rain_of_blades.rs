// Generated from the card store by `just card header`: notes go below the end marker.
//! Rain of Blades {W}
//! Instant
//!
//! Rain of Blades deals 1 damage to each attacking creature.
// End of the generated card header.
// Phase draft 59c06a4575e7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RainOfBlades
    .abilities(&[Ability::spell().effect(&Effect::DealDamage {
        to: Recipients::Permanents(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Attacking,
        ]))),
        amount: Amount::Fixed(1),
    })])
    .card();
