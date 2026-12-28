// Generated from the card store by `just card header`: notes go below the end marker.
//! Cephalid Vandal {1}{U}
//! Creature — Octopus Rogue, 1/1
//!
//! At the beginning of your upkeep, put a shred counter on this creature. Then mill a card for each
//! shred counter on this creature.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CephalidVandal
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            add_counters(this(), CounterKind::Shred, 1),
            Effect::Mill {
                player: you(),
                count: Amount::Counters(Objects::This, CounterKind::Shred),
            },
        ])),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::StopThen])
        .refers(&[(1, Reference::Name)])])
    .card();
