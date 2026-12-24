// Generated from the card store by `just card header`: notes go below the end marker.
//! Youthful Valkyrie {1}{W}
//! Creature — Angel, 1/3
//!
//! Flying
//! Whenever another Angel you control enters, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (unread bdc861f730e9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Subtype(Subtype::Angel),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::YouthfulValkyrie
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&add_counters(
        this(),
        CounterKind::PlusOne,
        1,
    ))])
    .card();
