// Generated from the card store by `just card header`: notes go below the end marker.
//! Field of Dreams {U}
//! World Enchantment
//!
//! Players play with the top card of their libraries revealed.
// End of the generated card header.
// Provisional (unread 98db08216fe4, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FieldOfDreams
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::EachPlayer,
        what: Governed::Player(PlayerRules::TOP_CARD_REVEALED),
        when: When::AsUsual,
    })])
    .card();
