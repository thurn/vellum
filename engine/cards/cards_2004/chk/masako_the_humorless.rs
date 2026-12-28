// Generated from the card store by `just card header`: notes go below the end marker.
//! Masako the Humorless {2}{W}
//! Legendary Creature — Human Advisor, 2/1
//!
//! Flash
//! Tapped creatures you control can block as though they were untapped.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MasakoTheHumorless
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::BlockThoughTapped(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
        when: When::AsUsual,
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
