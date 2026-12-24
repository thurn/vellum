// Generated from the card store by `just card header`: notes go below the end marker.
//! Victory's Envoy {3}{W}{W}
//! Creature — Human Cleric, 3/3
//!
//! At the beginning of your upkeep, put a +1/+1 counter on each other creature you control.
// End of the generated card header.
// Provisional (unread d65ec9dee787, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VictorysEnvoy
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&add_counters(
            Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
