// Generated from the card store by `just card header`: notes go below the end marker.
//! Xindi Surveyors {2}{G}
//! Creature — Xindi Scientist, 3/2
//!
//! Landfall — Whenever a land you control enters, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (unread dc1d5277dede, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::XindiSurveyors
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .landfall()
        .effect(&add_counters(this(), CounterKind::PlusOne, 1))])
    .card();
