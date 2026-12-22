// Generated from the card store by `just card header`: notes go below the end marker.
//! Frontline Rebel {2}{R}
//! Creature — Human Warrior, 3/3
//!
//! This creature attacks each combat if able.
// End of the generated card header.
// Phase draft 6ac1ac6b3b3a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FrontlineRebel
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::MustAttack(Objects::This),
        when: When::AsUsual,
    })])
    .card();
