// Generated from the card store by `just card header`: notes go below the end marker.
//! Dauthi Slayer {B}{B}
//! Creature — Dauthi Soldier, 2/2
//!
//! Shadow (This creature can block or be blocked by only creatures with shadow.)
//! This creature attacks each combat if able.
// End of the generated card header.
// Provisional (unread 7a918716dc2a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DauthiSlayer
    .keywords(Keywords::SHADOW)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::MustAttack(Objects::This),
        when: When::AsUsual,
    })])
    .card();
