// Generated from the card store by `just card header`: notes go below the end marker.
//! Good-Fortune Unicorn {1}{G}{W}
//! Creature — Unicorn, 2/2
//!
//! Whenever another creature you control enters, put a +1/+1 counter on that creature.
// End of the generated card header.
// Provisional (unread 0d57f80eec46, rulings, ui): `just set debt` says what is left to settle.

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
