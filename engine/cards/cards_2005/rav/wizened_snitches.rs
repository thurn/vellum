// Generated from the card store by `just card header`: notes go below the end marker.
//! Wizened Snitches {3}{U}
//! Creature — Faerie Rogue, 1/3
//!
//! Flying
//! Players play with the top card of their libraries revealed.
// End of the generated card header.
// Provisional (unread c6a2f767e5fc, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WizenedSnitches
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::EachPlayer,
        what: Governed::Player(PlayerRules::TOP_CARD_REVEALED),
        when: When::AsUsual,
    })])
    .card();
