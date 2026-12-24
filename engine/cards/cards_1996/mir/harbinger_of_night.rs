// Generated from the card store by `just card header`: notes go below the end marker.
//! Harbinger of Night {2}{B}{B}
//! Creature — Spirit, 2/3
//!
//! At the beginning of your upkeep, put a -1/-1 counter on each creature.
// End of the generated card header.
// Provisional (unread 36aae0c28750, rulings, ui): `just set debt` says what is left to settle.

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
