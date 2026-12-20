// Generated from the card store by `just card header`: notes go below the end marker.
//! Enduring Scalelord {4}{G}{W}
//! Creature — Dragon, 4/4
//!
//! Flying
//! Whenever one or more +1/+1 counters are put on another creature you control, you may put a +1/+1
//! counter on this creature.
// End of the generated card header.
// Phase draft cd3248676d89: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::counters_put(
    Some(CounterKind::PlusOne),
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
)
.batched();

pub static CARD: CardDef = Printed::EnduringScalelord
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .effect(&may(you(), &add_counters(this(), CounterKind::PlusOne, 1)))])
    .card();
