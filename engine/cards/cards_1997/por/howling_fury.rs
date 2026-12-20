// Generated from the card store by `just card header`: notes go below the end marker.
//! Howling Fury {2}{B}
//! Sorcery
//!
//! Target creature gets +4/+0 until end of turn.
// End of the generated card header.
// Phase draft 68edb19d010b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HowlingFury
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(4, 0)],
            Duration::EndOfTurn,
        ))])
    .card();
