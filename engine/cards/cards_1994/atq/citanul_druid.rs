// Generated from the card store by `just card header`: notes go below the end marker.
//! Citanul Druid {1}{G}
//! Creature — Human Druid, 1/1
//!
//! Whenever an opponent casts an artifact spell, put a +1/+1 counter on this creature.
// End of the generated card header.
// Phase draft 7fdd9fdf8c04: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CitanulDruid
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::EachOpponent,
        Filter::Types(Types::ARTIFACT),
    ))
    .effect(&add_counters(this(), CounterKind::PlusOne, 1))])
    .card();
