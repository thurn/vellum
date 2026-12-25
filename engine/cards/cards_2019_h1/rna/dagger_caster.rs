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
    .abilities(&[when_enters(&sequence(&[
        Effect::DealDamage {
            to: Recipients::Players(each_opponent()),
            amount: Amount::Fixed(1),
        },
        Effect::DealDamage {
            to: Recipients::Permanents(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]))),
            amount: Amount::Fixed(1),
        },
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
