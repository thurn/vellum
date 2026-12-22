// Generated from the card store by `just card header`: notes go below the end marker.
//! Harbinger of Night {2}{B}{B}
//! Creature — Spirit, 2/3
//!
//! At the beginning of your upkeep, put a -1/-1 counter on each creature.
// End of the generated card header.
// Phase draft 36aae0c28750: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HarbingerOfNight
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&add_counters(
            permanents(Filter::Types(Types::CREATURE)),
            CounterKind::MinusOne,
            1,
        )),
    ])
    .card();
