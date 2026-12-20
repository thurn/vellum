// Generated from the card store by `just card header`: notes go below the end marker.
//! Might of Oaks {3}{G}
//! Instant
//!
//! Target creature gets +7/+7 until end of turn.
// End of the generated card header.
// Phase draft 6f4b29f5df41: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MightOfOaks
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(7, 7)],
            Duration::EndOfTurn,
        ))])
    .card();
