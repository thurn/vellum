// Generated from the card store by `just card header`: notes go below the end marker.
//! Machinesmith Automaton {2}{R}
//! Artifact Creature — Robot Villain, 2/2
//!
//! Trample
//! Whenever another artifact you control enters, put a +1/+1 counter on this creature.
// End of the generated card header.
// Phase draft a4d440a98e25: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::MachinesmithAutomaton
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&add_counters(
        this(),
        CounterKind::PlusOne,
        1,
    ))])
    .card();
