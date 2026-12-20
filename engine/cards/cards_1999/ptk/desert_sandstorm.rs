// Generated from the card store by `just card header`: notes go below the end marker.
//! Desert Sandstorm {2}{R}
//! Sorcery
//!
//! Desert Sandstorm deals 1 damage to each creature.
// End of the generated card header.
// Phase draft 893fbed19a7a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DesertSandstorm
    .abilities(&[Ability::spell().effect(&Effect::DealDamage {
        to: Recipients::Permanents(permanents(Filter::Types(Types::CREATURE))),
        amount: Amount::Fixed(1),
    })])
    .card();
