// Generated from the card store by `just card header`: notes go below the end marker.
//! Gnat Miser {B}
//! Creature — Rat Shaman, 1/1
//!
//! Each opponent's maximum hand size is reduced by one.
// End of the generated card header.
// Provisional (unread 4eeb2253dc7f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GnatMiser
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::EachOpponent,
        what: Governed::MaximumHandSize(HandSize::Plus(-1)),
        when: When::AsUsual,
    })])
    .card();
