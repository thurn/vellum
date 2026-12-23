// Generated from the card store by `just card header`: notes go below the end marker.
//! Guardian of the Halls {1}{G}
//! Creature — Elf Soldier, 2/2
//!
//! Trample
//! {5}{G}{G}: Put three +1/+1 counters on this creature.
// End of the generated card header.
// Phase draft 0d832e93013a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GuardianOfTheHalls
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{5}{G}{G}"))).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            3,
        )),
    ])
    .card();
