// Generated from the card store by `just card header`: notes go below the end marker.
//! Reluctant Dounguard {2}{W}
//! Creature — Kithkin Soldier, 4/4
//!
//! This creature enters with two -1/-1 counters on it.
//! Whenever another creature you control enters while this creature has a -1/-1 counter on it,
//! remove a -1/-1 counter from this creature.
// End of the generated card header.
// Provisional (unread 7ec97a3c5a34, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::ReluctantDounguard
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::MinusOne,
            &Amount::Fixed(2),
        )),
        Ability::triggered(&TRIGGER_0)
            .triggers_while(&Condition::Compare(
                Amount::Counters(Objects::This, CounterKind::MinusOne),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&remove_counters(this(), CounterKind::MinusOne, 1)),
    ])
    .card();
