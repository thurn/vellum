// Generated from the card store by `just card header`: notes go below the end marker.
//! Give In to Violence {1}{B}
//! Instant
//!
//! Target creature gets +2/+2 and gains lifelink until end of turn.
// End of the generated card header.
// Phase draft 425c51340f64: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GiveInToViolence
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::LIFELINK),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
