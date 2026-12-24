// Generated from the card store by `just card header`: notes go below the end marker.
//! Latch Seeker {1}{U}{U}
//! Creature — Spirit, 3/1
//!
//! This creature can't be blocked.
// End of the generated card header.
// Provisional (unread 33ca9d215a41, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LatchSeeker
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::BeBlocked(Objects::This),
        when: When::AsUsual,
    })])
    .card();
