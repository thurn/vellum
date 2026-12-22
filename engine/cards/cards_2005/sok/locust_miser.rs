// Generated from the card store by `just card header`: notes go below the end marker.
//! Locust Miser {2}{B}{B}
//! Creature — Rat Shaman, 2/2
//!
//! Each opponent's maximum hand size is reduced by two.
// End of the generated card header.
// Phase draft 1639d8ab302f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LocustMiser
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::EachOpponent,
        what: Governed::MaximumHandSize(HandSize::Plus(-2)),
        when: When::AsUsual,
    })])
    .card();
