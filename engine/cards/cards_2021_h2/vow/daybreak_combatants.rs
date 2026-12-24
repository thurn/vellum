// Generated from the card store by `just card header`: notes go below the end marker.
//! Daybreak Combatants {2}{R}
//! Creature — Human Warrior, 2/2
//!
//! Haste (This creature can attack and {T} as soon as it comes under your control.)
//! When this creature enters, target creature gets +2/+0 until end of turn.
// End of the generated card header.
// Provisional (unread 8a591fe113f1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DaybreakCombatants
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(2, 0)],
            Duration::EndOfTurn,
        ))])
    .card();
