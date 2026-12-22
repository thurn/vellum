// Generated from the card store by `just card header`: notes go below the end marker.
//! Audacious Infiltrator {1}{W}
//! Creature — Dwarf Rogue, 3/1
//!
//! This creature can't be blocked by artifact creatures.
// End of the generated card header.
// Phase draft eb89ca6c64ef: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AudaciousInfiltrator
    .abilities(&[Ability::rule_change(&blocked_by(
        Objects::This,
        BlockedBy::Matching(&Filter::Types(Types::ARTIFACT)),
    ))])
    .card();
