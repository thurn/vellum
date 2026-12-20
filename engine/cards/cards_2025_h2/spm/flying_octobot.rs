// Generated from the card store by `just card header`: notes go below the end marker.
//! Flying Octobot {1}{U}
//! Artifact Creature — Robot Villain, 1/1
//!
//! Flying
//! Whenever another Villain you control enters, put a +1/+1 counter on this creature. This ability
//! triggers only once each turn.
// End of the generated card header.
// Phase draft 291f8eca617c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Subtype(Subtype::Villain),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::FlyingOctobot
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .triggers_once_each_turn()
        .effect(&add_counters(this(), CounterKind::PlusOne, 1))])
    .card();
