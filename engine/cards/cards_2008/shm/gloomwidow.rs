// Generated from the card store by `just card header`: notes go below the end marker.
//! Gloomwidow {2}{G}
//! Creature — Spider, 3/3
//!
//! Reach
//! This creature can block only creatures with flying.
// End of the generated card header.
// Provisional (unread 3b83fd1df864, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Gloomwidow
    .keywords(Keywords::REACH)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::BlocksOnly {
            blockers: Objects::This,
            attackers: &Filter::Keywords(Keywords::FLYING),
        },
        when: When::AsUsual,
    })])
    .card();
