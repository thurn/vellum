// Generated from the card store by `just card header`: notes go below the end marker.
//! Kinsbaile Skirmisher {1}{W}
//! Creature — Kithkin Soldier, 2/2
//!
//! When this creature enters, target creature gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread cca6f98694c9, rulings, ui): `just set debt` says what is left to settle.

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
