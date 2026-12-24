// Generated from the card store by `just card header`: notes go below the end marker.
//! Guardian of Pilgrims {1}{W}
//! Creature — Spirit Cleric, 2/2
//!
//! When this creature enters, target creature gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread b1c60f818816, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GuardianOfPilgrims
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        ))])
    .card();
