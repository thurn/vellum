// Generated from the card store by `just card header`: notes go below the end marker.
//! Dimir Spybug {U}{B}
//! Creature — Insect, 1/1
//!
//! Flying
//! Menace (This creature can't be blocked except by two or more creatures.)
//! Whenever you surveil, put a +1/+1 counter on this creature.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DimirSpybug
    .keywords(Keywords::FLYING.union(Keywords::MENACE))
    .abilities(&[
        Ability::triggered(&Trigger::surveils(Players::You)).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
