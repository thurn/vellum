// Generated from the card store by `just card header`: notes go below the end marker.
//! Seize the Initiative {W}
//! Instant
//!
//! Target creature gets +1/+1 and gains first strike until end of turn.
// End of the generated card header.
// Phase draft 0f80b626f4c9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeizeTheInitiative
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::FIRST_STRIKE),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
