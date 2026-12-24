// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Raider {1}{R}
//! Creature — Goblin Warrior, 2/2
//!
//! This creature can't block.
// End of the generated card header.
// Provisional (unread 32a59c64ce75, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinRaider
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Block(Objects::This),
        when: When::Never,
    })])
    .card();
