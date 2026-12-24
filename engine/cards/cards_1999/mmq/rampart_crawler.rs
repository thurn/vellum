// Generated from the card store by `just card header`: notes go below the end marker.
//! Rampart Crawler {B}
//! Creature — Lizard Mercenary, 1/1
//!
//! This creature can't be blocked by Walls.
// End of the generated card header.
// Provisional (unread 0ef2a996a409, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RampartCrawler
    .abilities(&[Ability::rule_change(&blocked_by(
        Objects::This,
        BlockedBy::Matching(&Filter::Subtype(Subtype::Wall)),
    ))])
    .card();
