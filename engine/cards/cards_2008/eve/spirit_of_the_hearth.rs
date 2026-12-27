// Generated from the card store by `just card header`: notes go below the end marker.
//! Spirit of the Hearth {4}{W}{W}
//! Creature — Cat Spirit, 4/5
//!
//! Flying
//! You have hexproof. (You can't be the target of spells or abilities your opponents control.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpiritOfTheHearth
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Player(PlayerRules::HEXPROOF),
        when: When::AsUsual,
    })])
    .card();
