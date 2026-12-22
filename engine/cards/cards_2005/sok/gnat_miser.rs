// Generated from the card store by `just card header`: notes go below the end marker.
//! Gnat Miser {B}
//! Creature — Rat Shaman, 1/1
//!
//! Each opponent's maximum hand size is reduced by one.
// End of the generated card header.
// Phase draft 4eeb2253dc7f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GnatMiser
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::EachOpponent,
        what: Governed::MaximumHandSize(HandSize::Plus(-1)),
        when: When::AsUsual,
    })])
    .card();
