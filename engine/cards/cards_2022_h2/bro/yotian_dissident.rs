// Generated from the card store by `just card header`: notes go below the end marker.
//! Yotian Dissident {G}{W}
//! Creature — Human Artificer, 1/1
//!
//! Whenever an artifact you control enters, put a +1/+1 counter on target creature you control.
// End of the generated card header.
// Provisional (unread 51655ffe2d71, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::YotianDissident
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&add_counters(target(), CounterKind::PlusOne, 1))])
    .card();
