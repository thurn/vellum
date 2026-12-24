// Generated from the card store by `just card header`: notes go below the end marker.
//! Sparkmage Apprentice {1}{R}
//! Creature — Human Wizard, 1/1
//!
//! When this creature enters, it deals 1 damage to any target.
// End of the generated card header.
// Provisional (unread 75ad8d219cef, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SparkmageApprentice
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1))])
    .card();
