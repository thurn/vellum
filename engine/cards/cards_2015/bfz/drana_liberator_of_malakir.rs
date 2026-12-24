// Generated from the card store by `just card header`: notes go below the end marker.
//! Drana, Liberator of Malakir {1}{B}{B}
//! Legendary Creature — Vampire Ally, 2/3
//!
//! Flying, first strike
//! Whenever Drana deals combat damage to a player, put a +1/+1 counter on each attacking creature
//! you control.
// End of the generated card header.
// Provisional (unread 978cd4c07fe6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DranaLiberatorOfMalakir
    .keywords(Keywords::FIRST_STRIKE.union(Keywords::FLYING))
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&add_counters(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Attacking,
            ])),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
