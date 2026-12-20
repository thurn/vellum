// Generated from the card store by `just card header`: notes go below the end marker.
//! Eyes of the Beholder {4}{B}{B}
//! Instant
//!
//! Target creature gets -11/-11 until end of turn.
// End of the generated card header.
// Phase draft 5f5e1bf25137: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EyesOfTheBeholder
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-11, -11)],
            Duration::EndOfTurn,
        ))])
    .card();
