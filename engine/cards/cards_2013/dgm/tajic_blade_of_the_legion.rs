// Generated from the card store by `just card header`: notes go below the end marker.
//! Tajic, Blade of the Legion {2}{R}{W}
//! Legendary Creature — Human Soldier, 2/2
//!
//! Indestructible
//! Battalion — Whenever Tajic and at least two other creatures attack, Tajic gets +5/+5 until end
//! of turn.
// End of the generated card header.
// Provisional (unread 42abc4da2910, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TajicBladeOfTheLegion
    .keywords(Keywords::INDESTRUCTIBLE)
    .abilities(&[Ability::triggered(&Trigger::BATTALION)
        .battalion()
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(5, 5)],
            Duration::EndOfTurn,
        ))])
    .card();
