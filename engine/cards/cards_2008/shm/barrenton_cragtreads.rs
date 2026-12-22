// Generated from the card store by `just card header`: notes go below the end marker.
//! Barrenton Cragtreads {2}{W/U}{W/U}
//! Creature — Kithkin Scout, 3/3
//!
//! This creature can't be blocked by red creatures.
// End of the generated card header.
// Phase draft 3d7eeb96b865: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BarrentonCragtreads
    .abilities(&[Ability::rule_change(&blocked_by(
        Objects::This,
        BlockedBy::Matching(&Filter::Colors(Colors::RED)),
    ))])
    .card();
