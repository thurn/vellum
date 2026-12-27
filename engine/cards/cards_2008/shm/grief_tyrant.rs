// Generated from the card store by `just card header`: notes go below the end marker.
//! Grief Tyrant {5}{B/R}
//! Creature — Horror, 8/8
//!
//! This creature enters with four -1/-1 counters on it.
//! When this creature dies, put a -1/-1 counter on target creature for each -1/-1 counter on this
//! creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GriefTyrant
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::MinusOne,
            &Amount::Fixed(4),
        )),
        Ability::triggered(&Trigger::DIES)
            .target(&TargetSpec::creature())
            .effect(&Effect::AddCounters {
                objects: target(),
                kind: CounterKind::MinusOne,
                count: Amount::Counters(Objects::This, CounterKind::MinusOne),
            }),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(1).refers(&[(1, Reference::Name)]),
    ])
    .card();
