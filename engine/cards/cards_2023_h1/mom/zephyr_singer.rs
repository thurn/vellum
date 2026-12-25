// Generated from the card store by `just card header`: notes go below the end marker.
//! Zephyr Singer {2}{U}{U}
//! Creature — Siren Pirate, 3/4
//!
//! Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell
//! pays for {1} or one mana of that creature's color.)
//! Flying, vigilance
//! When this creature enters, put a flying counter on each creature that convoked it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZephyrSinger
    .keywords(
        Keywords::CONVOKE
            .union(Keywords::FLYING)
            .union(Keywords::VIGILANCE),
    )
    .abilities(&[when_enters(&add_counters(
        Objects::Convoked,
        CounterKind::Flying,
        1,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
