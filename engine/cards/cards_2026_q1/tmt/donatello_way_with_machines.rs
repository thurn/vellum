// Generated from the card store by `just card header`: notes go below the end marker.
//! Donatello, Way with Machines {2}{U}
//! Legendary Creature — Mutant Ninja Turtle, 1/2
//!
//! Flying
//! Whenever an artifact you control enters, put a +1/+1 counter on Donatello.
// End of the generated card header.
// Provisional (unread 8f1b2aa807c9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::DonatelloWayWithMachines
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&add_counters(
        this(),
        CounterKind::PlusOne,
        1,
    ))])
    .card();
