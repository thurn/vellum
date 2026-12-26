// Generated from the card store by `just card header`: notes go below the end marker.
//! Boot Nipper {1}{B}
//! Creature — Beast, 2/1
//!
//! This creature enters with your choice of a deathtouch counter or a lifelink counter on it.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BootNipper
    .abilities(&[Ability::replacing(
        &Replacement::enters_with_choice_of_counters(&[
            CounterKind::Deathtouch,
            CounterKind::Lifelink,
        ]),
    )])
    .card();
