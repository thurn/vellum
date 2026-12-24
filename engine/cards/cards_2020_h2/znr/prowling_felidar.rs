// Generated from the card store by `just card header`: notes go below the end marker.
//! Prowling Felidar {3}{W}
//! Creature — Cat Beast, 2/3
//!
//! Vigilance
//! Landfall — Whenever a land you control enters, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (unread e161084c9d3b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::ProwlingFelidar
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .landfall()
        .effect(&add_counters(this(), CounterKind::PlusOne, 1))])
    .card();
