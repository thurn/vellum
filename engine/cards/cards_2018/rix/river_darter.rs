// Generated from the card store by `just card header`: notes go below the end marker.
//! River Darter {2}{U}
//! Creature — Merfolk Warrior, 2/3
//!
//! This creature can't be blocked by Dinosaurs.
// End of the generated card header.
// Phase draft 9b538e86c9a0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RiverDarter
    .abilities(&[Ability::rule_change(&blocked_by(
        Objects::This,
        BlockedBy::Matching(&Filter::Subtype(Subtype::Dinosaur)),
    ))])
    .card();
