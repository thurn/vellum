// Generated from the card store by `just card header`: notes go below the end marker.
//! Crash the Ramparts {2}{G}
//! Instant
//!
//! Target creature gets +3/+3 and gains trample until end of turn.
// End of the generated card header.
// Phase draft 1366657342b5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrashTheRamparts
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(3, 3),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
