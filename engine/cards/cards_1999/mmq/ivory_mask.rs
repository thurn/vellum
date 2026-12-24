// Generated from the card store by `just card header`: notes go below the end marker.
//! Ivory Mask {2}{W}{W}
//! Enchantment
//!
//! You have shroud. (You can't be the target of spells or abilities.)
// End of the generated card header.
// Provisional (unread 2c9f5f2a5bc0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IvoryMask
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Player(PlayerRules::SHROUD),
        when: When::AsUsual,
    })])
    .card();
