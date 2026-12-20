// Generated from the card store by `just card header`: notes go below the end marker.
//! Last Gasp {1}{B}
//! Instant
//!
//! Target creature gets -3/-3 until end of turn.
// End of the generated card header.
// Phase draft d1eaf9cb18b9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LastGasp
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-3, -3)],
            Duration::EndOfTurn,
        ))])
    .card();
