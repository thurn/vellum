// Generated from the card store by `just card header`: notes go below the end marker.
//! Golgari Raiders {3}{G}
//! Creature — Elf Warrior, 0/0
//!
//! Haste
//! Undergrowth — This creature enters with a +1/+1 counter on it for each creature card in your
//! graveyard.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GolgariRaiders
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::replacing(&Replacement::enters_with_counters(
        CounterKind::PlusOne,
        &Amount::Count(&Objects::InZoneOf {
            zone: Zone::Graveyard,
            players: &Players::You,
            filter: creature(),
        }),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
