// Generated from the card store by `just card header`: notes go below the end marker.
//! Raven's Run Dragoon {2}{G/W}{G/W}
//! Creature — Elf Knight, 3/3
//!
//! This creature can't be blocked by black creatures.
// End of the generated card header.
// Phase draft 44c4ed26c5a3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RavensRunDragoon
    .abilities(&[Ability::rule_change(&blocked_by(
        Objects::This,
        BlockedBy::Matching(&Filter::Colors(Colors::BLACK)),
    ))])
    .card();
