// Generated from the card store by `just card header`: notes go below the end marker.
//! Tenth District Guard {1}{W}
//! Creature — Human Soldier, 2/2
//!
//! When this creature enters, target creature gets +0/+1 until end of turn.
// End of the generated card header.
// Provisional (unread dca025d152c3, rulings, ui): `just set debt` says what is left to settle.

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
