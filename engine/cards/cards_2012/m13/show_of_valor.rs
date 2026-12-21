// Generated from the card store by `just card header`: notes go below the end marker.
//! Show of Valor {1}{W}
//! Instant
//!
//! Target creature gets +2/+4 until end of turn.
// End of the generated card header.
// Phase draft 011e611a30aa: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShowOfValor
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(2, 4)],
            Duration::EndOfTurn,
        ))])
    .card();
