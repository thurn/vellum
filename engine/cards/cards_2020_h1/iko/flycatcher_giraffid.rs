// Generated from the card store by `just card header`: notes go below the end marker.
//! Flycatcher Giraffid {4}{G}
//! Creature — Antelope Lizard, 3/5
//!
//! This creature enters with your choice of a reach counter or a vigilance counter on it.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlycatcherGiraffid
    .abilities(&[Ability::replacing(
        &Replacement::enters_with_choice_of_counters(&[CounterKind::Reach, CounterKind::Vigilance]),
    )])
    .card();
