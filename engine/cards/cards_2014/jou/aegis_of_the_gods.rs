// Generated from the card store by `just card header`: notes go below the end marker.
//! Aegis of the Gods {1}{W}
//! Enchantment Creature — Human Soldier, 2/1
//!
//! You have hexproof. (You can't be the target of spells or abilities your opponents control.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AegisOfTheGods
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Player(PlayerRules::HEXPROOF),
        when: When::AsUsual,
    })])
    .card();
