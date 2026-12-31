// Generated from the card store by `just card header`: notes go below the end marker.
//! Caverns of Despair {2}{R}{R}
//! World Enchantment
//!
//! No more than two creatures can attack each combat.
//! No more than two creatures can block each combat.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CavernsOfDespair
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::CombatLimit {
                attackers: Some(2),
                blockers: None,
            },
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::CombatLimit {
                attackers: None,
                blockers: Some(2),
            },
            when: When::AsUsual,
        }),
    ])
    .card();
