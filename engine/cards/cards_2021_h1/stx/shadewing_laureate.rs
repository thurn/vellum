// Generated from the card store by `just card header`: notes go below the end marker.
//! Shadewing Laureate {W}{W/B}{B}
//! Creature — Human Warlock, 2/2
//!
//! Flying
//! Whenever another creature you control with flying dies, put a +1/+1 counter on target creature
//! you control.
// End of the generated card header.
// Phase draft 1b36450a2fb1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        Filter::Keywords(Keywords::FLYING),
    ])),
);

pub static CARD: CardDef = Printed::ShadewingLaureate
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&add_counters(target(), CounterKind::PlusOne, 1))])
    .card();
