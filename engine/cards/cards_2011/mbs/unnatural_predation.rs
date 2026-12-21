// Generated from the card store by `just card header`: notes go below the end marker.
//! Unnatural Predation {G}
//! Instant
//!
//! Target creature gets +1/+1 and gains trample until end of turn.
// End of the generated card header.
// Phase draft 33691ec3e4fd: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnnaturalPredation
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
