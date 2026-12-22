// Generated from the card store by `just card header`: notes go below the end marker.
//! Barkshell Blessing {G/W}
//! Instant
//!
//! Target creature gets +2/+2 until end of turn.
//! Conspire (As you cast this spell, you may tap two untapped creatures you control that share a
//! color with it. When you do, copy it and you may choose a new target for the copy.)
// End of the generated card header.
// Phase draft 68c3b3daa9d1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BarkshellBlessing
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        ))])
    .casting(&[CastingOption::Conspire])
    .card();
