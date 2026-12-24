// Generated from the card store by `just card header`: notes go below the end marker.
//! Covert Operative {4}{U}
//! Creature — Human Wizard, 3/2
//!
//! This creature can't be blocked.
// End of the generated card header.
// Provisional (unread 83d552c08a17, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CovertOperative
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::BeBlocked(Objects::This),
        when: When::AsUsual,
    })])
    .card();
