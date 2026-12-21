// Generated from the card store by `just card header`: notes go below the end marker.
//! Kinsbaile Skirmisher {1}{W}
//! Creature — Kithkin Soldier, 2/2
//!
//! When this creature enters, target creature gets +1/+1 until end of turn.
// End of the generated card header.
// Phase draft cca6f98694c9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KinsbaileSkirmisher
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        ))])
    .card();
