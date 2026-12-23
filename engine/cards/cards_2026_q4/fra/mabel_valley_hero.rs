// Generated from the card store by `just card header`: notes go below the end marker.
//! Mabel, Valley Hero {1}{R}{W}
//! Legendary Creature — Mouse Soldier, 1/2
//!
//! Whenever Mabel or another creature you control enters, put a +1/+1 counter on target creature
//! that entered this turn.
// End of the generated card header.
// Phase draft 3e6e185f8794: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::MabelValleyHero
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::EnteredThisTurn]),
        ))
        .effect(&add_counters(target(), CounterKind::PlusOne, 1))])
    .card();
