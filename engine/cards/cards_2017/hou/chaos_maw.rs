// Generated from the card store by `just card header`: notes go below the end marker.
//! Chaos Maw {5}{R}{R}
//! Creature — Hellion, 6/6
//!
//! When this creature enters, it deals 3 damage to each other creature.
// End of the generated card header.
// Phase draft ae7f9829a254: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChaosMaw
    .abilities(&[when_enters(&Effect::DealDamage {
        to: Recipients::Permanents(Objects::Other(&permanents(Filter::Types(Types::CREATURE)))),
        amount: Amount::Fixed(3),
    })])
    .card();
