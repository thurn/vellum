// Generated from the card store by `just card header`: notes go below the end marker.
//! Begin the Invasion {X}{W}{U}{B}{R}{G}
//! Sorcery
//!
//! Search your library for up to X battle cards with different names, put them onto the
//! battlefield, then shuffle.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BeginTheInvasion
    .abilities(&[Ability::spell().effect(&Effect::Search {
        player: you(),
        filter: Filter::Types(Types::BATTLE),
        count: Amount::X,
        found: Found::DifferentNamesOntoBattlefield,
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
