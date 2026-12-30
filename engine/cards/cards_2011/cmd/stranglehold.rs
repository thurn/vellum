// Generated from the card store by `just card header`: notes go below the end marker.
//! Stranglehold {3}{R}
//! Enchantment
//!
//! Your opponents can't search libraries.
//! If an opponent would begin an extra turn, that player skips that turn instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Stranglehold
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachOpponent,
            what: Governed::SearchLibraries,
            when: When::Never,
        }),
        Ability::replacing(&Replacement::skips_extra_turns(Players::EachOpponent)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
