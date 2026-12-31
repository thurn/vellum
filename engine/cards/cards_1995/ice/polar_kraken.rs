// Generated from the card store by `just card header`: notes go below the end marker.
//! Polar Kraken {8}{U}{U}{U}
//! Creature — Kraken, 11/11
//!
//! Trample
//! This creature enters tapped.
//! Cumulative upkeep—Sacrifice a land. (At the beginning of your upkeep, put an age counter on this
//! permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PolarKraken
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::replacing(&Replacement::ENTERS_TAPPED)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
