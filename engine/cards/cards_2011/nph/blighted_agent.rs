// Generated from the card store by `just card header`: notes go below the end marker.
//! Blighted Agent {1}{U}
//! Creature — Phyrexian Human Rogue, 1/1
//!
//! Infect (This creature deals damage to creatures in the form of -1/-1 counters and to players in
//! the form of poison counters.)
//! This creature can't be blocked.
// End of the generated card header.
// Provisional (unread a2c275de0d41, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlightedAgent
    .keywords(Keywords::INFECT)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::BeBlocked(Objects::This),
        when: When::AsUsual,
    })])
    .card();
