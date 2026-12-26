// Generated from the card store by `just card header`: notes go below the end marker.
//! Rhizome Lurcher {2}{B}{G}
//! Creature — Fungus Zombie, 2/2
//!
//! Undergrowth — This creature enters with a number of +1/+1 counters on it equal to the number of
//! creature cards in your graveyard.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RhizomeLurcher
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
