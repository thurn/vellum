// Generated from the card store by `just card header`: notes go below the end marker.
//! Thought Eater {1}{U}
//! Creature — Beast, 2/2
//!
//! Flying
//! Your maximum hand size is reduced by three.
// End of the generated card header.
// Phase draft 99bb0ec03017: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThoughtEater
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::MaximumHandSize(HandSize::Plus(-3)),
        when: When::AsUsual,
    })])
    .card();
