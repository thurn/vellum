// Generated from the card store by `just card header`: notes go below the end marker.
//! Ivory Mask {2}{W}{W}
//! Enchantment
//!
//! You have shroud. (You can't be the target of spells or abilities.)
// End of the generated card header.
// Phase draft 2c9f5f2a5bc0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IvoryMask
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Player(PlayerRules::SHROUD),
        when: When::AsUsual,
    })])
    .card();
