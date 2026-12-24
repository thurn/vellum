// Generated from the card store by `just card header`: notes go below the end marker.
//! Daybreak Charger {1}{W}
//! Creature — Unicorn, 3/1
//!
//! When this creature enters, target creature gets +2/+0 until end of turn.
// End of the generated card header.
// Provisional (unread 7fbb704e3783, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DaybreakCharger
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(2, 0)],
            Duration::EndOfTurn,
        ))])
    .card();
