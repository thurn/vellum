// Generated from the card store by `just card header`: notes go below the end marker.
//! Tenth District Guard {1}{W}
//! Creature — Human Soldier, 2/2
//!
//! When this creature enters, target creature gets +0/+1 until end of turn.
// End of the generated card header.
// Phase draft dca025d152c3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TenthDistrictGuard
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(0, 1)],
            Duration::EndOfTurn,
        ))])
    .card();
