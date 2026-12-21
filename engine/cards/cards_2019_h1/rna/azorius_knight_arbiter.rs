// Generated from the card store by `just card header`: notes go below the end marker.
//! Azorius Knight-Arbiter {3}{W}{U}
//! Creature — Human Knight, 2/5
//!
//! Vigilance
//! This creature can't be blocked.
// End of the generated card header.
// Phase draft ef50236194cc: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AzoriusKnightArbiter
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::BeBlocked(Objects::This),
        when: When::AsUsual,
    })])
    .card();
