// Generated from the card store by `just card header`: notes go below the end marker.
//! Good-Fortune Unicorn {1}{G}{W}
//! Creature — Unicorn, 2/2
//!
//! Whenever another creature you control enters, put a +1/+1 counter on that creature.
// End of the generated card header.
// Phase draft 0d57f80eec46: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::GoodFortuneUnicorn
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&add_counters(
        that_card(),
        CounterKind::PlusOne,
        1,
    ))])
    .card();
