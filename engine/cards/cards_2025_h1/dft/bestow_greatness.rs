// Generated from the card store by `just card header`: notes go below the end marker.
//! Bestow Greatness {2}{G}
//! Instant
//!
//! Target creature gets +4/+4 and gains trample until end of turn.
// End of the generated card header.
// Phase draft f95f88648ccf: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BestowGreatness
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(4, 4),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
