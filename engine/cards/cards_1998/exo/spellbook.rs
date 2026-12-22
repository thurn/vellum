// Generated from the card store by `just card header`: notes go below the end marker.
//! Spellbook {0}
//! Artifact — Book
//!
//! You have no maximum hand size.
// End of the generated card header.
// Phase draft feef11800938: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Spellbook
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Player(PlayerRules::NO_MAXIMUM_HAND_SIZE),
        when: When::AsUsual,
    })])
    .card();
