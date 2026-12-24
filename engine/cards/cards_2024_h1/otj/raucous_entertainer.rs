// Generated from the card store by `just card header`: notes go below the end marker.
//! Raucous Entertainer {1}{G}
//! Creature — Plant Bard, 2/2
//!
//! {1}, {T}: Put a +1/+1 counter on each creature you control that entered this turn.
// End of the generated card header.
// Provisional (unread 68a72311e3b2, rulings, ui): `just set debt` says what is left to settle.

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
