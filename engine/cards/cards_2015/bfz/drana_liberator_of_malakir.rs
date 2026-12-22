// Generated from the card store by `just card header`: notes go below the end marker.
//! Drana, Liberator of Malakir {1}{B}{B}
//! Legendary Creature — Vampire Ally, 2/3
//!
//! Flying, first strike
//! Whenever Drana deals combat damage to a player, put a +1/+1 counter on each attacking creature
//! you control.
// End of the generated card header.
// Phase draft 978cd4c07fe6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
