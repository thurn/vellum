// Generated from the card store by `just card header`: notes go below the end marker.
//! Kyren Glider {1}{R}
//! Creature — Goblin, 1/1
//!
//! Flying
//! This creature can't block.
// End of the generated card header.
// Provisional (unread a730d298c026, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KyrenGlider
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Block(Objects::This),
        when: When::Never,
    })])
    .card();
