// Generated from the card store by `just card header`: notes go below the end marker.
//! Lifecrafter's Gift {3}{G}
//! Instant
//!
//! Put a +1/+1 counter on target creature, then put a +1/+1 counter on each creature you control
//! with a +1/+1 counter on it.
// End of the generated card header.
// Provisional (unread 753a2bb149e4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LifecraftersGift
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            add_counters(target(), CounterKind::PlusOne, 1),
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
