// Generated from the card store by `just card header`: notes go below the end marker.
//! Grimdancer {1}{B}{B}
//! Creature — Nightmare, 3/3
//!
//! This creature enters with your choice of two different counters on it from among menace,
//! deathtouch, and lifelink.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Grimdancer
    .abilities(&[Ability::replacing(
        &Replacement::enters_with_counter_choice(
            &[
                CounterKind::Menace,
                CounterKind::Deathtouch,
                CounterKind::Lifelink,
            ],
            2,
        ),
    )])
    .card();
