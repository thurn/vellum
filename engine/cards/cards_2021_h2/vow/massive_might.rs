// Generated from the card store by `just card header`: notes go below the end marker.
//! Massive Might {G}
//! Instant
//!
//! Target creature gets +2/+2 and gains trample until end of turn.
// End of the generated card header.
// Phase draft c54358896201: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MassiveMight
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
