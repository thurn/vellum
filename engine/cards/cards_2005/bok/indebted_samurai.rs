// Generated from the card store by `just card header`: notes go below the end marker.
//! Indebted Samurai {3}{W}
//! Creature — Human Samurai, 2/3
//!
//! Bushido 1 (Whenever this creature blocks or becomes blocked, it gets +1/+1 until end of turn.)
//! Whenever a Samurai you control dies, you may put a +1/+1 counter on this creature.
// End of the generated card header.
// Phase draft 4bde39d32d0b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Samurai),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::IndebtedSamurai
    .abilities(&[
        Ability::bushido(1),
        Ability::triggered(&TRIGGER_0)
            .effect(&may(you(), &add_counters(this(), CounterKind::PlusOne, 1))),
    ])
    .card();
