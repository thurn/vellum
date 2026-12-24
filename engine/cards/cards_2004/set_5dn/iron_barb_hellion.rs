// Generated from the card store by `just card header`: notes go below the end marker.
//! Iron-Barb Hellion {5}{R}
//! Creature — Hellion Beast, 5/4
//!
//! Haste
//! This creature can't block.
// End of the generated card header.
// Provisional (unread d7f9278381a6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IronBarbHellion
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Block(Objects::This),
        when: When::Never,
    })])
    .card();
