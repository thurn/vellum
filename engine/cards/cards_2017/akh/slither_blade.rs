// Generated from the card store by `just card header`: notes go below the end marker.
//! Slither Blade {U}
//! Creature — Snake Rogue, 1/2
//!
//! This creature can't be blocked.
// End of the generated card header.
// Phase draft 0fbb41d63fe4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SlitherBlade
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::BeBlocked(Objects::This),
        when: When::AsUsual,
    })])
    .card();
