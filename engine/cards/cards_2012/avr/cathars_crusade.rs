// Generated from the card store by `just card header`: notes go below the end marker.
//! Cathars' Crusade {3}{W}{W}
//! Enchantment
//!
//! Whenever a creature you control enters, put a +1/+1 counter on each creature you control.
// End of the generated card header.
// Provisional (unread 0f6efed7892c, rulings, ui): `just set debt` says what is left to settle.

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
