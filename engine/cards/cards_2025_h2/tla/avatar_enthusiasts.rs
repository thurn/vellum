// Generated from the card store by `just card header`: notes go below the end marker.
//! Avatar Enthusiasts {2}{W}
//! Creature — Human Peasant Ally, 2/2
//!
//! Whenever another Ally you control enters, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (unread c939acdd95ce, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Subtype(Subtype::Ally),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::AvatarEnthusiasts
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&add_counters(
        this(),
        CounterKind::PlusOne,
        1,
    ))])
    .card();
