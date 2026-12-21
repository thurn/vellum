// Generated from the card store by `just card header`: notes go below the end marker.
//! Thunder Dragon {5}{R}{R}
//! Creature — Dragon, 5/5
//!
//! Flying
//! When this creature enters, it deals 3 damage to each creature without flying.
// End of the generated card header.
// Phase draft 753754a1ea25: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThunderDragon
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&Effect::DealDamage {
        to: Recipients::Permanents(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::Keywords(Keywords::FLYING)),
        ]))),
        amount: Amount::Fixed(3),
    })])
    .card();
