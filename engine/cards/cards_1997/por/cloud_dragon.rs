// Generated from the card store by `just card header`: notes go below the end marker.
//! Cloud Dragon {5}{U}
//! Creature — Illusion Dragon, 5/4
//!
//! Flying
//! This creature can block only creatures with flying.
// End of the generated card header.
// Provisional (unread 2a7cc74b28f0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CloudDragon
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
