// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Chainwhirler {R}{R}{R}
//! Creature — Goblin Warrior, 3/3
//!
//! First strike
//! When this creature enters, it deals 1 damage to each opponent and each creature and planeswalker
//! they control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinChainwhirler
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[when_enters(&Effect::DealDamage {
        to: Recipients::Both(
            each_opponent(),
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE.union(Types::PLANESWALKER)),
                Filter::Whose(&Players::EachOpponent),
            ])),
        ),
        amount: Amount::Fixed(1),
    })])
    .card();
