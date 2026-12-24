// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Brigand {1}{R}
//! Creature — Goblin Warrior, 2/2
//!
//! This creature attacks each combat if able.
// End of the generated card header.
// Provisional (unread 57ffacf7f269, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinBrigand
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::MustAttack(Objects::This),
        when: When::AsUsual,
    })])
    .card();
