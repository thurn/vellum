// Generated from the card store by `just card header`: notes go below the end marker.
//! EPF Point Squad {1}{R/W}{R/W}
//! Creature — Human Soldier, 2/1
//!
//! Alliance — Whenever another creature you control enters, put a +1/+1 counter on this creature.
// End of the generated card header.
// Phase draft 8563c634c946: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::EpfPointSquad
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&add_counters(
        this(),
        CounterKind::PlusOne,
        1,
    ))])
    .flavor_words(&[FlavorWord::new(0, "Alliance")])
    .card();
