// Generated from the card store by `just card header`: notes go below the end marker.
//! Spellbook {0}
//! Artifact — Book
//!
//! You have no maximum hand size.
// End of the generated card header.
// Provisional (unread feef11800938, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Spellbook
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Player(PlayerRules::NO_MAXIMUM_HAND_SIZE),
        when: When::AsUsual,
    })])
    .card();
