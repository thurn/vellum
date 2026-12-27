// Generated from the card store by `just card header`: notes go below the end marker.
//! Gluttonous Slime {2}{G}
//! Creature — Ooze, 2/2
//!
//! Flash
//! Devour 1 (As this creature enters, you may sacrifice any number of creatures. It enters with
//! that many +1/+1 counters on it.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GluttonousSlime
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::devour(1)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
