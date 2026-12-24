// Generated from the card store by `just card header`: notes go below the end marker.
//! Midnight Banshee {3}{B}{B}{B}
//! Creature — Spirit, 5/5
//!
//! Wither (This deals damage to creatures in the form of -1/-1 counters.)
//! At the beginning of your upkeep, put a -1/-1 counter on each nonblack creature.
// End of the generated card header.
// Provisional (unread 713f30bed6f7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MidnightBanshee
    .keywords(Keywords::WITHER)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&add_counters(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Colors(Colors::BLACK)),
            ])),
            CounterKind::MinusOne,
            1,
        )),
    ])
    .card();
