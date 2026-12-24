// Generated from the card store by `just card header`: notes go below the end marker.
//! Gleam of Battle {4}{R}{W}
//! Enchantment
//!
//! Whenever a creature you control attacks, put a +1/+1 counter on it.
// End of the generated card header.
// Provisional (unread 2bf1467028a8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::GleamOfBattle
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&add_counters(
        that_card(),
        CounterKind::PlusOne,
        1,
    ))])
    .card();
