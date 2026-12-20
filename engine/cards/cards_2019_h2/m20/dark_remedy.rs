// Generated from the card store by `just card header`: notes go below the end marker.
//! Dark Remedy {1}{B}
//! Instant
//!
//! Target creature gets +1/+3 until end of turn.
// End of the generated card header.
// Phase draft 1ae07afcd1f5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DarkRemedy
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(1, 3)],
            Duration::EndOfTurn,
        ))])
    .card();
