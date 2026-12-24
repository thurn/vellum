// Generated from the card store by `just card header`: notes go below the end marker.
//! Chaos Maw {5}{R}{R}
//! Creature — Hellion, 6/6
//!
//! When this creature enters, it deals 3 damage to each other creature.
// End of the generated card header.
// Provisional (unread ae7f9829a254, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChaosMaw
    .abilities(&[when_enters(&Effect::DealDamage {
        to: Recipients::Permanents(Objects::Other(&permanents(Filter::Types(Types::CREATURE)))),
        amount: Amount::Fixed(3),
    })])
    .card();
