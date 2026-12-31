// Generated from the card store by `just card header`: notes go below the end marker.
//! Revelation {G}
//! World Enchantment
//!
//! Players play with their hands revealed.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Revelation
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::EachPlayer,
        what: Governed::Player(PlayerRules::HAND_REVEALED),
        when: When::AsUsual,
    })])
    .card();
