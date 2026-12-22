// Generated from the card store by `just card header`: notes go below the end marker.
//! Mudbrawler Raiders {2}{R/G}{R/G}
//! Creature — Goblin Warrior, 3/3
//!
//! This creature can't be blocked by blue creatures.
// End of the generated card header.
// Phase draft ce6c65247fb8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MudbrawlerRaiders
    .abilities(&[Ability::rule_change(&blocked_by(
        Objects::This,
        BlockedBy::Matching(&Filter::Colors(Colors::BLUE)),
    ))])
    .card();
