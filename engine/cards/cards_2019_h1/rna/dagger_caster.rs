// Generated from the card store by `just card header`: notes go below the end marker.
//! Dagger Caster {3}{R}
//! Creature — Lizard Rogue, 2/3
//!
//! When this creature enters, it deals 1 damage to each opponent and 1 damage to each creature your
//! opponents control.
// End of the generated card header.
// Provisional (unread f5db4e81766b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DaggerCaster
    .abilities(&[when_enters(&Effect::DealDamageSplit {
        from: this(),
        parts: &[
            (Recipients::Players(each_opponent()), Amount::Fixed(1)),
            (
                Recipients::Permanents(permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]))),
                Amount::Fixed(1),
            ),
        ],
    })])
    .card();
