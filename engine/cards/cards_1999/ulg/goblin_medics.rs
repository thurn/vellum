// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Medics {2}{R}
//! Creature — Goblin Shaman, 1/1
//!
//! Whenever this creature becomes tapped, it deals 1 damage to any target.
// End of the generated card header.
// Provisional (unread b815e31bd6bb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinMedics
    .abilities(&[Ability::triggered(&Trigger::BECOMES_TAPPED)
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1))])
    .card();
