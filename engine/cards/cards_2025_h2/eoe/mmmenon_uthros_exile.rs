// Generated from the card store by `just card header`: notes go below the end marker.
//! Mm'menon, Uthros Exile {1}{U}{R}
//! Legendary Creature — Jellyfish Advisor, 1/3
//!
//! Flying
//! Whenever an artifact you control enters, put a +1/+1 counter on target creature.
// End of the generated card header.
// Provisional (unread ddb28d96e749, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::MmmenonUthrosExile
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .target(&TargetSpec::creature())
        .effect(&add_counters(target(), CounterKind::PlusOne, 1))])
    .card();
