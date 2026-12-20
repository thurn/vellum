// Generated from the card store by `just card header`: notes go below the end marker.
//! Fatal Fumes {3}{B}
//! Instant
//!
//! Target creature gets -4/-2 until end of turn.
// End of the generated card header.
// Phase draft fb508ab2ecbf: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FatalFumes
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-4, -2)],
            Duration::EndOfTurn,
        ))])
    .card();
