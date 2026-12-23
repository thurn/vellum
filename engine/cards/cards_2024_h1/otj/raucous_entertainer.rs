// Generated from the card store by `just card header`: notes go below the end marker.
//! Raucous Entertainer {1}{G}
//! Creature — Plant Bard, 2/2
//!
//! {1}, {T}: Put a +1/+1 counter on each creature you control that entered this turn.
// End of the generated card header.
// Phase draft 68a72311e3b2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RaucousEntertainer
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP])).effect(&add_counters(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::EnteredThisTurn,
            ])),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
