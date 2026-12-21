// Generated from the card store by `just card header`: notes go below the end marker.
//! Berserkers of Blood Ridge {4}{R}
//! Creature — Human Berserker, 4/4
//!
//! This creature attacks each combat if able.
// End of the generated card header.
// Phase draft 5cbeab742d09: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BerserkersOfBloodRidge
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::MustAttack(Objects::This),
        when: When::AsUsual,
    })])
    .card();
