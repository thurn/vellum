// Generated from the card store by `just card header`: notes go below the end marker.
//! Tidal Kraken {5}{U}{U}{U}
//! Creature — Kraken, 6/6
//!
//! This creature can't be blocked.
// End of the generated card header.
// Provisional (unread 69c021af4ed5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TidalKraken
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::BeBlocked(Objects::This),
        when: When::AsUsual,
    })])
    .card();
