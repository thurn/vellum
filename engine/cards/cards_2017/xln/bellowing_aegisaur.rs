// Generated from the card store by `just card header`: notes go below the end marker.
//! Bellowing Aegisaur {5}{W}
//! Creature — Dinosaur, 3/5
//!
//! Enrage — Whenever this creature is dealt damage, put a +1/+1 counter on each other creature you
//! control.
// End of the generated card header.
// Phase draft f802ac6e31ab: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BellowingAegisaur
    .abilities(&[Ability::triggered(&Trigger::IS_DEALT_DAMAGE)
        .enrage()
        .effect(&add_counters(
            Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            CounterKind::PlusOne,
            1,
        ))])
    .card();
