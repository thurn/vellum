// Generated from the card store by `just card header`: notes go below the end marker.
//! Invisible Stalker {1}{U}
//! Creature — Human Rogue, 1/1
//!
//! Hexproof (This creature can't be the target of spells or abilities your opponents control.)
//! This creature can't be blocked.
// End of the generated card header.
// Provisional (unread b55211573031, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InvisibleStalker
    .keywords(Keywords::HEXPROOF)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::BeBlocked(Objects::This),
        when: When::AsUsual,
    })])
    .card();
