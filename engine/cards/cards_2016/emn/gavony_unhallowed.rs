// Generated from the card store by `just card header`: notes go below the end marker.
//! Gavony Unhallowed {3}{B}
//! Creature — Zombie, 2/4
//!
//! Whenever another creature you control dies, put a +1/+1 counter on this creature.
// End of the generated card header.
// Phase draft 0e39ffc83157: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::GavonyUnhallowed
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&add_counters(
        this(),
        CounterKind::PlusOne,
        1,
    ))])
    .card();
