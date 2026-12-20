// Generated from the card store by `just card header`: notes go below the end marker.
//! Bull Rush {R}
//! Instant
//!
//! Target creature gets +2/+0 until end of turn.
// End of the generated card header.
// Phase draft 070234763a6c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BullRush
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(2, 0)],
            Duration::EndOfTurn,
        ))])
    .card();
