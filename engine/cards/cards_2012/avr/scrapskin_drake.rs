// Generated from the card store by `just card header`: notes go below the end marker.
//! Scrapskin Drake {2}{U}
//! Creature — Zombie Drake, 2/3
//!
//! Flying (This creature can't be blocked except by creatures with flying or reach.)
//! This creature can block only creatures with flying.
// End of the generated card header.
// Provisional (unread fc369eeb9bc2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScrapskinDrake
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
