// Generated from the card store by `just card header`: notes go below the end marker.
//! Precise Strike {R}
//! Instant
//!
//! Target creature gets +1/+0 and gains first strike until end of turn.
// End of the generated card header.
// Phase draft 3294721faf9c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PreciseStrike
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::FIRST_STRIKE),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
