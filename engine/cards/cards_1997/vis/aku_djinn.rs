// Generated from the card store by `just card header`: notes go below the end marker.
//! Aku Djinn {3}{B}{B}
//! Creature — Djinn, 5/6
//!
//! Trample
//! At the beginning of your upkeep, put a +1/+1 counter on each creature each opponent controls.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AkuDjinn
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&add_counters(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ])),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
