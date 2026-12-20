// Generated from the card store by `just card header`: notes go below the end marker.
//! Unnatural Speed {R}
//! Instant — Arcane
//!
//! Target creature gains haste until end of turn.
// End of the generated card header.
// Phase draft e1a1740d3b01: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnnaturalSpeed
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::HASTE)],
            Duration::EndOfTurn,
        ))])
    .card();
