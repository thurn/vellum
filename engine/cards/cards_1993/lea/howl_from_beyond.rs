// Generated from the card store by `just card header`: notes go below the end marker.
//! Howl from Beyond {X}{B}
//! Instant
//!
//! Target creature gets +X/+0 until end of turn.
// End of the generated card header.
// Phase draft 2b4bab98b471: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HowlFromBeyond
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::plus_pt_by(&Amount::X, &Amount::Fixed(0))],
            Duration::EndOfTurn,
        ))])
    .card();
