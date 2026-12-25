// Generated from the card store by `just card header`: notes go below the end marker.
//! Vaporkin {1}{U}
//! Creature — Elemental, 2/1
//!
//! Flying
//! This creature can block only creatures with flying.
// End of the generated card header.
// Provisional (unread 64822c771247, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Vaporkin
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::BlocksOnly {
            blockers: Objects::This,
            attackers: &Filter::Keywords(Keywords::FLYING),
        },
        when: When::AsUsual,
    })])
    .card();
