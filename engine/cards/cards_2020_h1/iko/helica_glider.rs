// Generated from the card store by `just card header`: notes go below the end marker.
//! Helica Glider {2}{W}
//! Creature — Nightmare Squirrel, 2/2
//!
//! This creature enters with your choice of a flying counter or a first strike counter on it.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HelicaGlider
    .abilities(&[Ability::replacing(
        &Replacement::enters_with_choice_of_counters(&[
            CounterKind::Flying,
            CounterKind::FirstStrike,
        ]),
    )])
    .card();
