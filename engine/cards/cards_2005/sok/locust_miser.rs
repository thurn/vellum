// Generated from the card store by `just card header`: notes go below the end marker.
//! Locust Miser {2}{B}{B}
//! Creature — Rat Shaman, 2/2
//!
//! Each opponent's maximum hand size is reduced by two.
// End of the generated card header.
// Provisional (unread 1639d8ab302f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LocustMiser
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::EachOpponent,
        what: Governed::MaximumHandSize(HandSize::Plus(-2)),
        when: When::AsUsual,
    })])
    .card();
