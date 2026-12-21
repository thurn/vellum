// Generated from the card store by `just card header`: notes go below the end marker.
//! Uncaged Fury {2}{R}
//! Instant
//!
//! Target creature gets +1/+1 and gains double strike until end of turn.
// End of the generated card header.
// Phase draft 122872681f4e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UncagedFury
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::DOUBLE_STRIKE),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
