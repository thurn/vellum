// Generated from the card store by `just card header`: notes go below the end marker.
//! Rampart Crawler {B}
//! Creature — Lizard Mercenary, 1/1
//!
//! This creature can't be blocked by Walls.
// End of the generated card header.
// Phase draft 0ef2a996a409: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RampartCrawler
    .abilities(&[Ability::rule_change(&blocked_by(
        Objects::This,
        BlockedBy::Matching(&Filter::Subtype(Subtype::Wall)),
    ))])
    .card();
