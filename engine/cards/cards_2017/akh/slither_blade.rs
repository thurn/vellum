// Generated from the card store by `just card header`: notes go below the end marker.
//! Slither Blade {U}
//! Creature — Snake Rogue, 1/2
//!
//! This creature can't be blocked.
// End of the generated card header.
// Provisional (unread 0fbb41d63fe4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SlitherBlade
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::BeBlocked(Objects::This),
        when: When::AsUsual,
    })])
    .card();
