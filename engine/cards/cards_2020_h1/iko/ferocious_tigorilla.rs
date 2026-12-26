// Generated from the card store by `just card header`: notes go below the end marker.
//! Ferocious Tigorilla {3}{R}
//! Creature — Cat Ape, 4/3
//!
//! This creature enters with your choice of a trample counter or a menace counter on it. (A
//! creature with menace can't be blocked except by two or more creatures.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FerociousTigorilla
    .abilities(&[Ability::replacing(
        &Replacement::enters_with_choice_of_counters(&[CounterKind::Trample, CounterKind::Menace]),
    )])
    .card();
