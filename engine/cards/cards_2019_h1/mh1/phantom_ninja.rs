// Generated from the card store by `just card header`: notes go below the end marker.
//! Phantom Ninja {1}{U}{U}
//! Creature — Illusion Ninja, 2/2
//!
//! This creature can't be blocked.
// End of the generated card header.
// Provisional (unread 12c11185c888, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PhantomNinja
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::BeBlocked(Objects::This),
        when: When::AsUsual,
    })])
    .card();
