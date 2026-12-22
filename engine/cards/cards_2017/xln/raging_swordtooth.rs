// Generated from the card store by `just card header`: notes go below the end marker.
//! Raging Swordtooth {3}{R}{G}
//! Creature — Dinosaur, 5/5
//!
//! Trample
//! When this creature enters, it deals 1 damage to each other creature.
// End of the generated card header.
// Phase draft 6d8d76c8a955: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RagingSwordtooth
    .keywords(Keywords::TRAMPLE)
    .abilities(&[when_enters(&Effect::DealDamage {
        to: Recipients::Permanents(Objects::Other(&permanents(Filter::Types(Types::CREATURE)))),
        amount: Amount::Fixed(1),
    })])
    .card();
