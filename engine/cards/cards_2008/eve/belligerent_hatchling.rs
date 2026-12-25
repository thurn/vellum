// Generated from the card store by `just card header`: notes go below the end marker.
//! Belligerent Hatchling {3}{R/W}
//! Creature — Elemental, 6/6
//!
//! First strike
//! This creature enters with four -1/-1 counters on it.
//! Whenever you cast a red spell, remove a -1/-1 counter from this creature.
//! Whenever you cast a white spell, remove a -1/-1 counter from this creature.
// End of the generated card header.
// Provisional (unread 317e58746ced, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BelligerentHatchling
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::MinusOne,
            &Amount::Fixed(4),
        )),
        Ability::triggered(&Trigger::casts(Players::You, Filter::Colors(Colors::RED)))
            .effect(&remove_counters(this(), CounterKind::MinusOne, 1)),
        Ability::triggered(&Trigger::casts(Players::You, Filter::Colors(Colors::WHITE)))
            .effect(&remove_counters(this(), CounterKind::MinusOne, 1)),
    ])
    .card();
