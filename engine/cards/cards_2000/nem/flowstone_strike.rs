// Generated from the card store by `just card header`: notes go below the end marker.
//! Flowstone Strike {1}{R}
//! Instant
//!
//! Target creature gets +1/-1 and gains haste until end of turn.
// End of the generated card header.
// Phase draft 97b676de7a4c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlowstoneStrike
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(1, -1),
                Modification::AddKeywords(Keywords::HASTE),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
