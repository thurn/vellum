// Generated from the card store by `just card header`: notes go below the end marker.
//! Fanatical Fever {2}{G}{G}
//! Instant
//!
//! Target creature gets +3/+0 and gains trample until end of turn.
// End of the generated card header.
// Phase draft 658874589a7c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FanaticalFever
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(3, 0),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
