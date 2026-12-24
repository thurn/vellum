// Generated from the card store by `just card header`: notes go below the end marker.
//! Vinelasher Kudzu {1}{G}
//! Creature — Plant, 1/1
//!
//! Landfall — Whenever a land you control enters, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (unread 2f0ad4551beb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::VinelasherKudzu
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .landfall()
        .effect(&add_counters(this(), CounterKind::PlusOne, 1))])
    .card();
