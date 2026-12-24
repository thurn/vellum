// Generated from the card store by `just card header`: notes go below the end marker.
//! Hardy Veteran {1}{G}
//! Creature — Human Warrior, 2/2
//!
//! During your turn, this creature gets +0/+2.
// End of the generated card header.
// Provisional (unread 53aa9470474b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HardyVeteran
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::TurnOf(Players::You)),
        modifications: &[Modification::ModifyPt(0, 2)],
    })])
    .card();
