// Generated from the card store by `just card header`: notes go below the end marker.
//! Barricade Breaker {7}
//! Artifact Creature — Juggernaut, 7/5
//!
//! Improvise (Your artifacts can help cast this spell. Each artifact you tap after you're done
//! activating mana abilities pays for {1}.)
//! This creature attacks each combat if able.
// End of the generated card header.
// Phase draft ada85d500e7a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BarricadeBreaker
    .keywords(Keywords::IMPROVISE)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::MustAttack(Objects::This),
        when: When::AsUsual,
    })])
    .card();
