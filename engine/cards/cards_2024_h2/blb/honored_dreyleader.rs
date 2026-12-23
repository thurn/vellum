// Generated from the card store by `just card header`: notes go below the end marker.
//! Honored Dreyleader {2}{G}
//! Creature — Squirrel Warrior, 1/1
//!
//! Trample
//! When this creature enters, put a +1/+1 counter on it for each other Squirrel and/or Food you
//! control.
//! Whenever another Squirrel or Food you control enters, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

/// Squirrels and Foods you control.
const KIN: Filter = Filter::All(&[
    Filter::AnyOf(&[
        Filter::Subtype(Subtype::Squirrel),
        Filter::Subtype(Subtype::Food),
    ]),
    yours(),
]);

pub static CARD: CardDef = Printed::HonoredDreyleader
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        when_enters(&Effect::AddCounters {
            objects: this(),
            kind: CounterKind::PlusOne,
            count: Amount::Count(&Objects::Other(&permanents(KIN))),
        }),
        Ability::triggered(&Trigger::of(TriggerEvent::Enters, Subject::Another(KIN)))
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card();
