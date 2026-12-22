// Generated from the card store by `just card header`: notes go below the end marker.
//! Graceful Adept {2}{U}
//! Creature — Human Wizard, 1/3
//!
//! You have no maximum hand size.
// End of the generated card header.
// Phase draft e26109b1ec1d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GracefulAdept
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Player(PlayerRules::NO_MAXIMUM_HAND_SIZE),
        when: When::AsUsual,
    })])
    .card();
