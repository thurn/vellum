// Generated from the card store by `just card header`: notes go below the end marker.
//! Wingfold Pteron {5}{U}
//! Creature — Dinosaur, 3/6
//!
//! This creature enters with your choice of a flying counter or a hexproof counter on it. (A
//! creature with hexproof can't be the target of spells or abilities your opponents control.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WingfoldPteron
    .abilities(&[Ability::replacing(
        &Replacement::enters_with_choice_of_counters(&[CounterKind::Flying, CounterKind::Hexproof]),
    )])
    .card();
