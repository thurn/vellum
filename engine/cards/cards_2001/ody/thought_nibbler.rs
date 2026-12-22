// Generated from the card store by `just card header`: notes go below the end marker.
//! Thought Nibbler {U}
//! Creature — Beast, 1/1
//!
//! Flying
//! Your maximum hand size is reduced by two.
// End of the generated card header.
// Phase draft ce6cbae37944: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThoughtNibbler
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::MaximumHandSize(HandSize::Plus(-2)),
        when: When::AsUsual,
    })])
    .card();
