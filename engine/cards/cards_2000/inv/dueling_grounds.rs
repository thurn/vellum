// Generated from the card store by `just card header`: notes go below the end marker.
//! Dueling Grounds {1}{G}{W}
//! Enchantment
//!
//! No more than one creature can attack each combat.
//! No more than one creature can block each combat.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DuelingGrounds
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::CombatLimit {
                attackers: Some(1),
                blockers: None,
            },
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::CombatLimit {
                attackers: None,
                blockers: Some(1),
            },
            when: When::AsUsual,
        }),
    ])
    .card();
