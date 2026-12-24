// Generated from the card store by `just card header`: notes go below the end marker.
//! Tattermunge Maniac {R/G}
//! Creature — Goblin Warrior, 2/1
//!
//! This creature attacks each combat if able.
// End of the generated card header.
// Provisional (unread 082030412a76, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TattermungeManiac
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::MustAttack(Objects::This),
        when: When::AsUsual,
    })])
    .card();
