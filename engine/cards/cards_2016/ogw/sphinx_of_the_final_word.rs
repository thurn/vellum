// Generated from the card store by `just card header`: notes go below the end marker.
//! Sphinx of the Final Word {5}{U}{U}
//! Creature — Sphinx, 5/5
//!
//! This spell can't be countered.
//! Flying
//! Hexproof (This creature can't be the target of spells or abilities your opponents control.)
//! Instant and sorcery spells you control can't be countered.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SphinxOfTheFinalWord
    .keywords(Keywords::FLYING.union(Keywords::HEXPROOF))
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Counter(Objects::This),
            when: When::Never,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Counter(Objects::All {
                zone: Zone::Stack,
                filter: instant_or_sorcery(),
            }),
            when: When::Never,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
