// Generated from the card store by `just card header`: notes go below the end marker.
//! Shape the Sands {G}
//! Instant
//!
//! Target creature gets +0/+5 and gains reach until end of turn. (It can block creatures with
//! flying.)
// End of the generated card header.
// Phase draft 6c865aafc954: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShapeTheSands
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(0, 5),
                Modification::AddKeywords(Keywords::REACH),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
