// Generated from the card store by `just card header`: notes go below the end marker.
//! Interjection {W}
//! Instant
//!
//! Target creature gets +2/+2 and gains first strike until end of turn.
// End of the generated card header.
// Phase draft 8041e0b5a0ed: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Interjection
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
