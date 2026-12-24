// Generated from the card store by `just card header`: notes go below the end marker.
//! Mudbutton Torchrunner {2}{R}
//! Creature — Goblin Warrior, 1/1
//!
//! When this creature dies, it deals 3 damage to any target.
// End of the generated card header.
// Provisional (unread 97a57d4494ee, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MudbuttonTorchrunner
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(3))])
    .card();
