// Generated from the card store by `just card header`: notes go below the end marker.
//! Faithful Watchdog {G}{W}
//! Creature — Dog, 0/0
//!
//! Vigilance
//! This creature enters with three +1/+1 counters on it.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FaithfulWatchdog
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::replacing(&Replacement::enters_with_counters(
        CounterKind::PlusOne,
        &Amount::Fixed(3),
    ))])
    .card();
