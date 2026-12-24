// Generated from the card store by `just card header`: notes go below the end marker.
//! Celebrity Fencer {3}{W}
//! Creature — Elf Druid, 3/2
//!
//! Alliance — Whenever another creature you control enters, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (unread 529ceaae4493, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::CelebrityFencer
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&add_counters(
        this(),
        CounterKind::PlusOne,
        1,
    ))])
    .flavor_words(&[FlavorWord::new(0, "Alliance")])
    .card();
