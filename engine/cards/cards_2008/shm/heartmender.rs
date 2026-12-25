// Generated from the card store by `just card header`: notes go below the end marker.
//! Heartmender {2}{G/W}{G/W}
//! Creature — Elemental, 2/2
//!
//! At the beginning of your upkeep, remove a -1/-1 counter from each creature you control.
//! Persist (When this creature dies, if it had no -1/-1 counters on it, return it to the
//! battlefield under its owner's control with a -1/-1 counter on it.)
// End of the generated card header.
// Provisional (unread 1e67a246ebce, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Heartmender
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(
            &remove_counters(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                CounterKind::MinusOne,
                1,
            ),
        ),
        Ability::persist(),
    ])
    .card();
