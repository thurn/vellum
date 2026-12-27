// Generated from the card store by `just card header`: notes go below the end marker.
//! Scale Blessing {3}{W}
//! Instant
//!
//! Bolster 1, then put a +1/+1 counter on each creature you control with a +1/+1 counter on it. (To
//! bolster 1, choose a creature with the least toughness among creatures you control and put a
//! +1/+1 counter on it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScaleBlessing
    .abilities(&[Ability::spell().effect(&sequence(&[
        bolster(1),
        add_counters(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                with_counter(CounterKind::PlusOne),
            ])),
            CounterKind::PlusOne,
            1,
        ),
    ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Then])
        .refers(&[(0, Reference::It)])])
    .card();
