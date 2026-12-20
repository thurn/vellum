// Generated from the card store by `just card header`: notes go below the end marker.
//! Farbog Boneflinger {4}{B}
//! Creature — Zombie, 2/2
//!
//! When this creature enters, target creature gets -2/-2 until end of turn.
// End of the generated card header.
// Phase draft 22236d49b6f8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FarbogBoneflinger
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-2, -2)],
            Duration::EndOfTurn,
        ))])
    .card();
