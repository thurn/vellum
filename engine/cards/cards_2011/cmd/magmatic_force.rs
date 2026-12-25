// Generated from the card store by `just card header`: notes go below the end marker.
//! Magmatic Force {5}{R}{R}{R}
//! Creature — Elemental, 7/7
//!
//! At the beginning of each upkeep, this creature deals 3 damage to any target.
// End of the generated card header.
// Provisional (unread a795cda98d9b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MagmaticForce
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(3)),
    ])
    .card();
