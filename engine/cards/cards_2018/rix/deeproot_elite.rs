// Generated from the card store by `just card header`: notes go below the end marker.
//! Deeproot Elite {1}{G}
//! Creature — Merfolk Warrior, 1/1
//!
//! Whenever another Merfolk you control enters, put a +1/+1 counter on target Merfolk you control.
// End of the generated card header.
// Provisional (unread a0901ce57241, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Subtype(Subtype::Merfolk),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::DeeprootElite
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Subtype(Subtype::Merfolk),
                Filter::Whose(&Players::You),
            ]),
        ))
        .effect(&add_counters(target(), CounterKind::PlusOne, 1))])
    .card();
