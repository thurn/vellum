// Generated from the card store by `just card header`: notes go below the end marker.
//! Unruly Mob {1}{W}
//! Creature — Human, 1/1
//!
//! Whenever another creature you control dies, put a +1/+1 counter on this creature.
// End of the generated card header.
// Phase draft 30325d346766: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::UnrulyMob
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&add_counters(
        this(),
        CounterKind::PlusOne,
        1,
    ))])
    .card();
