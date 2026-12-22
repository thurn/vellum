// Generated from the card store by `just card header`: notes go below the end marker.
//! Steel Leaf Champion {G}{G}{G}
//! Creature — Elf Knight, 5/4
//!
//! This creature can't be blocked by creatures with power 2 or less.
// End of the generated card header.
// Phase draft 798d18bfb50e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SteelLeafChampion
    .abilities(&[Ability::rule_change(&blocked_by(
        Objects::This,
        BlockedBy::Matching(&power_at_most(2)),
    ))])
    .card();
