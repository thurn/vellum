// Generated from the card store by `just card header`: notes go below the end marker.
//! Cloud Elemental {2}{U}
//! Creature — Elemental, 2/3
//!
//! Flying
//! This creature can block only creatures with flying.
// End of the generated card header.
// Provisional (unread e15db4c9e0ba, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CloudElemental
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
