// Generated from the card store by `just card header`: notes go below the end marker.
//! Oran-Rief Ooze {2}{G}
//! Creature — Ooze, 2/2
//!
//! When this creature enters, put a +1/+1 counter on target creature you control.
//! Whenever this creature attacks, put a +1/+1 counter on each attacking creature with a +1/+1
//! counter on it.
// End of the generated card header.
// Provisional (unread 4ed074a68bd1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OranRiefOoze
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        whenever_attacks(&add_counters(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Attacking,
                with_counter(CounterKind::PlusOne),
            ])),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
