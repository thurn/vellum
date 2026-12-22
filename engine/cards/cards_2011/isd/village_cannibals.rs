// Generated from the card store by `just card header`: notes go below the end marker.
//! Village Cannibals {2}{B}
//! Creature — Human, 2/2
//!
//! Whenever another Human creature dies, put a +1/+1 counter on this creature.
// End of the generated card header.
// Phase draft 2602b29d1ca6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Subtype(Subtype::Human),
    ])),
);

pub static CARD: CardDef = Printed::VillageCannibals
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&add_counters(
        this(),
        CounterKind::PlusOne,
        1,
    ))])
    .card();
