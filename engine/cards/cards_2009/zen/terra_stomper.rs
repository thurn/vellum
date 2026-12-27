// Generated from the card store by `just card header`: notes go below the end marker.
//! Terra Stomper {3}{G}{G}{G}
//! Creature — Beast, 8/8
//!
//! This spell can't be countered.
//! Trample (This creature can deal excess combat damage to the player or planeswalker it's
//! attacking.)
// End of the generated card header.
// Provisional (unread 626ce1bebd7c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TerraStomper
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::EachPlayer,
        what: Governed::Counter(Objects::This),
        when: When::Never,
    })])
    .card();
