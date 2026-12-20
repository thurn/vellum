// Generated from the card store by `just card header`: notes go below the end marker.
//! Flaming Fist Officer {2}{W}
//! Creature — Gnome Soldier, 2/2
//!
//! Whenever another creature you control leaves the battlefield, put a +1/+1 counter on this
//! creature.
// End of the generated card header.
// Phase draft f272cf0cb62e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Leaves,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::FlamingFistOfficer
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&add_counters(
        this(),
        CounterKind::PlusOne,
        1,
    ))])
    .card();
