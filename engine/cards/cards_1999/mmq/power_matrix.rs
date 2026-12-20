// Generated from the card store by `just card header`: notes go below the end marker.
//! Power Matrix {4}
//! Artifact
//!
//! {T}: Target creature gets +1/+1 and gains flying, first strike, and trample until end of turn.
// End of the generated card header.
// Phase draft 9a0ed1a029c2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PowerMatrix
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(
                    Keywords::FLYING
                        .union(Keywords::FIRST_STRIKE)
                        .union(Keywords::TRAMPLE),
                ),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
