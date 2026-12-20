// Generated from the card store by `just card header`: notes go below the end marker.
//! Borborygmos {3}{R}{R}{G}{G}
//! Legendary Creature — Cyclops, 6/7
//!
//! Trample
//! Whenever Borborygmos deals combat damage to a player, put a +1/+1 counter on each creature you
//! control.
// End of the generated card header.
// Phase draft a3ef6bc27fa9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Borborygmos
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&add_counters(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
