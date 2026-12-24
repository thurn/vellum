// Generated from the card store by `just card header`: notes go below the end marker.
//! Crazed Goblin {R}
//! Creature — Goblin Warrior, 1/1
//!
//! This creature attacks each combat if able.
// End of the generated card header.
// Provisional (unread a6b3f1fbf268, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrazedGoblin
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::MustAttack(Objects::This),
        when: When::AsUsual,
    })])
    .card();
