// Generated from the card store by `just card header`: notes go below the end marker.
//! Pull Under {5}{B}
//! Instant — Arcane
//!
//! Target creature gets -5/-5 until end of turn.
// End of the generated card header.
// Phase draft 061a7404edf0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PullUnder
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-5, -5)],
            Duration::EndOfTurn,
        ))])
    .card();
