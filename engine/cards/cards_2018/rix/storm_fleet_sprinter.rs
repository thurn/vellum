// Generated from the card store by `just card header`: notes go below the end marker.
//! Storm Fleet Sprinter {1}{U}{R}
//! Creature — Human Pirate, 2/2
//!
//! Haste
//! This creature can't be blocked.
// End of the generated card header.
// Provisional (unread 697a4feabcad, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StormFleetSprinter
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::BeBlocked(Objects::This),
        when: When::AsUsual,
    })])
    .card();
