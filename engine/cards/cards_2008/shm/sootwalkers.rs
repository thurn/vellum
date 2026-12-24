// Generated from the card store by `just card header`: notes go below the end marker.
//! Sootwalkers {2}{B/R}{B/R}
//! Creature — Elemental Rogue, 3/3
//!
//! This creature can't be blocked by white creatures.
// End of the generated card header.
// Provisional (unread c2576c9176f2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Sootwalkers
    .abilities(&[Ability::rule_change(&blocked_by(
        Objects::This,
        BlockedBy::Matching(&Filter::Colors(Colors::WHITE)),
    ))])
    .card();
