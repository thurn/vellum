// Generated from the card store by `just card header`: notes go below the end marker.
//! Belbe's Percher {2}{B}
//! Creature — Bird, 2/2
//!
//! Flying
//! This creature can block only creatures with flying.
// End of the generated card header.
// Provisional (unread 4ec776c0c485, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BelbesPercher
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
