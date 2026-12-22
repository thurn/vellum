// Generated from the card store by `just card header`: notes go below the end marker.
//! Wanderbrine Rootcutters {2}{U/B}{U/B}
//! Creature — Merfolk Rogue, 3/3
//!
//! This creature can't be blocked by green creatures.
// End of the generated card header.
// Phase draft 126fcc30f8a3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WanderbrineRootcutters
    .abilities(&[Ability::rule_change(&blocked_by(
        Objects::This,
        BlockedBy::Matching(&Filter::Colors(Colors::GREEN)),
    ))])
    .card();
