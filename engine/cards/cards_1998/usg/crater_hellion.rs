// Generated from the card store by `just card header`: notes go below the end marker.
//! Crater Hellion {4}{R}{R}
//! Creature — Hellion Beast, 6/6
//!
//! Echo {4}{R}{R} (At the beginning of your upkeep, if this came under your control since the
//! beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
//! When this creature enters, it deals 4 damage to each other creature.
// End of the generated card header.
// Phase draft d4bb1dd31371: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CraterHellion
    .abilities(&[
        Ability::echo(mana("{4}{R}{R}")),
        when_enters(&Effect::DealDamage {
            to: Recipients::Permanents(Objects::Other(&permanents(Filter::Types(Types::CREATURE)))),
            amount: Amount::Fixed(4),
        }),
    ])
    .card();
