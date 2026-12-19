// Generated from the card store by `just card header`: notes go below the end marker.
//! Antagonize {1}{R}
//! Instant
//!
//! Target creature gets +4/+3 until end of turn.
// End of the generated card header.
// Phase draft b7d0c189367e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Antagonize
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(4, 3)],
            Duration::EndOfTurn,
        ))])
    .card();
