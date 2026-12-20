// Generated from the card store by `just card header`: notes go below the end marker.
//! Cathars' Crusade {3}{W}{W}
//! Enchantment
//!
//! Whenever a creature you control enters, put a +1/+1 counter on each creature you control.
// End of the generated card header.
// Phase draft 0f6efed7892c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::CatharsCrusade
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&add_counters(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        CounterKind::PlusOne,
        1,
    ))])
    .card();
