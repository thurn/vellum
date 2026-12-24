// Generated from the card store by `just card header`: notes go below the end marker.
//! Jhessian Infiltrator {G}{U}
//! Creature — Human Rogue, 2/2
//!
//! This creature can't be blocked.
// End of the generated card header.
// Provisional (unread b25f23d14610, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JhessianInfiltrator
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::BeBlocked(Objects::This),
        when: When::AsUsual,
    })])
    .card();
