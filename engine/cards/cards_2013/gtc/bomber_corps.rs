// Generated from the card store by `just card header`: notes go below the end marker.
//! Bomber Corps {1}{R}
//! Creature — Human Soldier, 1/2
//!
//! Battalion — Whenever this creature and at least two other creatures attack, this creature deals
//! 1 damage to any target.
// End of the generated card header.
// Provisional (unread 0c240e03dc6f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BomberCorps
    .abilities(&[Ability::triggered(&Trigger::BATTALION)
        .battalion()
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1))])
    .card();
