// Generated from the card store by `just card header`: notes go below the end marker.
//! Sootwalkers {2}{B/R}{B/R}
//! Creature — Elemental Rogue, 3/3
//!
//! This creature can't be blocked by white creatures.
// End of the generated card header.
// Phase draft c2576c9176f2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Sootwalkers
    .abilities(&[Ability::rule_change(&blocked_by(
        Objects::This,
        BlockedBy::Matching(&Filter::Colors(Colors::WHITE)),
    ))])
    .card();
