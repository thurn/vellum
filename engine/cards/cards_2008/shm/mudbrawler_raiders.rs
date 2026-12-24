// Generated from the card store by `just card header`: notes go below the end marker.
//! Mudbrawler Raiders {2}{R/G}{R/G}
//! Creature — Goblin Warrior, 3/3
//!
//! This creature can't be blocked by blue creatures.
// End of the generated card header.
// Provisional (unread ce6c65247fb8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MudbrawlerRaiders
    .abilities(&[Ability::rule_change(&blocked_by(
        Objects::This,
        BlockedBy::Matching(&Filter::Colors(Colors::BLUE)),
    ))])
    .card();
