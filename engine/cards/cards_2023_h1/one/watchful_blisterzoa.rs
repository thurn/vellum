// Generated from the card store by `just card header`: notes go below the end marker.
//! Watchful Blisterzoa {4}{U}{U}
//! Creature — Phyrexian Jellyfish, 4/4
//!
//! Flying
//! This creature enters with an oil counter on it.
//! When this creature dies, draw cards equal to the number of oil counters on it.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WatchfulBlisterzoa
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Oil,
            &Amount::Fixed(1),
        )),
        Ability::triggered(&Trigger::DIES).effect(&Effect::Draw {
            player: you(),
            count: Amount::Counters(Objects::This, CounterKind::Oil),
        }),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(1).refers(&[(1, Reference::It)]),
    ])
    .card();
