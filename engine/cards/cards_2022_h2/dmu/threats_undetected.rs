// Generated from the card store by `just card header`: notes go below the end marker.
//! Threats Undetected {2}{G}
//! Sorcery
//!
//! Search your library for up to four creature cards with different powers and reveal them. An
//! opponent chooses two of those cards. Shuffle the chosen cards into your library and put the rest
//! into your hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThreatsUndetected
    .abilities(&[Ability::spell().effect(&Effect::Search {
        player: you(),
        filter: creature(),
        count: Amount::Fixed(4),
        found: Found::DifferentQualityOpponentShuffles {
            quality: Quality::Power,
            shuffle: 2,
        },
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
