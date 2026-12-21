// Generated from the card store by `just card header`: notes go below the end marker.
//! Zealous Strike {1}{W}
//! Instant
//!
//! Target creature gets +2/+2 and gains first strike until end of turn.
// End of the generated card header.
// Phase draft 9d8b11544dad: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZealousStrike
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::FIRST_STRIKE),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
