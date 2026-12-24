// Generated from the card store by `just card header`: notes go below the end marker.
//! EPF Point Squad {1}{R/W}{R/W}
//! Creature — Human Soldier, 2/1
//!
//! Alliance — Whenever another creature you control enters, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (unread 8563c634c946, rulings, ui): `just set debt` says what is left to settle.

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
