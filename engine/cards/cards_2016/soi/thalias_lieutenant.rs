// Generated from the card store by `just card header`: notes go below the end marker.
//! Thalia's Lieutenant {1}{W}
//! Creature — Human Soldier, 1/1
//!
//! When this creature enters, put a +1/+1 counter on each other Human you control.
//! Whenever another Human you control enters, put a +1/+1 counter on this creature.
// End of the generated card header.
// Phase draft ff98ed98399a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Subtype(Subtype::Human),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::ThaliasLieutenant
    .abilities(&[
        when_enters(&add_counters(
            Objects::Other(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Human),
                Filter::Whose(&Players::You),
            ]))),
            CounterKind::PlusOne,
            1,
        )),
        Ability::triggered(&TRIGGER_0).effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card();
