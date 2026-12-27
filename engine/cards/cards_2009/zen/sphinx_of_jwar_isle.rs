// Generated from the card store by `just card header`: notes go below the end marker.
//! Sphinx of Jwar Isle {4}{U}{U}
//! Creature — Sphinx, 5/5
//!
//! Flying
//! Shroud (This creature can't be the target of spells or abilities.)
//! You may look at the top card of your library any time.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SphinxOfJwarIsle
    .keywords(Keywords::FLYING.union(Keywords::SHROUD))
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Player(PlayerRules::LOOK_AT_TOP_OF_LIBRARY),
        when: When::AsUsual,
    })])
    .card();
