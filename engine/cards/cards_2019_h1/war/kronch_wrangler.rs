// Generated from the card store by `just card header`: notes go below the end marker.
//! Kronch Wrangler {1}{G}
//! Creature — Human Warrior, 2/1
//!
//! Trample
//! Whenever a creature you control with power 4 or greater enters, put a +1/+1 counter on this
//! creature.
// End of the generated card header.
// Phase draft 1e8885344c45: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        power_at_least(4),
    ])),
);

pub static CARD: CardDef = Printed::KronchWrangler
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&add_counters(
        this(),
        CounterKind::PlusOne,
        1,
    ))])
    .card();
