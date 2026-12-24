// Generated from the card store by `just card header`: notes go below the end marker.
//! Soulcatcher {1}{W}
//! Creature — Bird Soldier, 1/1
//!
//! Flying
//! Whenever a creature with flying dies, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (unread b9f2c2af8ff1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Keywords(Keywords::FLYING),
    ])),
);

pub static CARD: CardDef = Printed::Soulcatcher
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&add_counters(
        this(),
        CounterKind::PlusOne,
        1,
    ))])
    .card();
