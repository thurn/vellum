// Generated from the card store by `just card header`: notes go below the end marker.
//! Rising Populace {2}{W}
//! Creature — Human, 2/2
//!
//! Whenever another creature or planeswalker you control dies, put a +1/+1 counter on this
//! creature.
// End of the generated card header.
// Provisional (unread 300c853e8133, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::Another(Filter::AnyOf(&[
        Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        Filter::All(&[
            Filter::Types(Types::PLANESWALKER),
            Filter::Whose(&Players::You),
        ]),
    ])),
);

pub static CARD: CardDef = Printed::RisingPopulace
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&add_counters(
        this(),
        CounterKind::PlusOne,
        1,
    ))])
    .card();
