// Generated from the card store by `just card header`: notes go below the end marker.
//! Blister Beetle {1}{B}
//! Creature — Insect, 1/1
//!
//! When this creature enters, target creature gets -1/-1 until end of turn.
// End of the generated card header.
// Phase draft 513d8e548458: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlisterBeetle
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-1, -1)],
            Duration::EndOfTurn,
        ))])
    .card();
