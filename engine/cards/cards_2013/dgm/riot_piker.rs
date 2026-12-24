// Generated from the card store by `just card header`: notes go below the end marker.
//! Riot Piker {1}{R}
//! Creature — Goblin Berserker, 2/1
//!
//! First strike
//! This creature attacks each combat if able.
// End of the generated card header.
// Provisional (unread f06a6ee1de29, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RiotPiker
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::MustAttack(Objects::This),
        when: When::AsUsual,
    })])
    .card();
