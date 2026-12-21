// Generated from the card store by `just card header`: notes go below the end marker.
//! Wring Flesh {B}
//! Instant
//!
//! Target creature gets -3/-1 until end of turn.
// End of the generated card header.
// Phase draft 0f431d9b63c9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WringFlesh
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-3, -1)],
            Duration::EndOfTurn,
        ))])
    .card();
