// Generated from the card store by `just card header`: notes go below the end marker.
//! Lash of Malice {B}
//! Instant
//!
//! Target creature gets +2/-2 until end of turn.
// End of the generated card header.
// Phase draft 642a79175f6c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LashOfMalice
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(2, -2)],
            Duration::EndOfTurn,
        ))])
    .card();
