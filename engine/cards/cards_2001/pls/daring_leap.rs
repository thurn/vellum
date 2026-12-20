// Generated from the card store by `just card header`: notes go below the end marker.
//! Daring Leap {1}{W}{U}
//! Instant
//!
//! Target creature gets +1/+1 and gains flying and first strike until end of turn.
// End of the generated card header.
// Phase draft 189aa7f80fb9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DaringLeap
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::FLYING.union(Keywords::FIRST_STRIKE)),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
