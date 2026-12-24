// Generated from the card store by `just card header`: notes go below the end marker.
//! Akoum Boulderfoot {4}{R}{R}
//! Creature — Giant Warrior, 4/5
//!
//! When this creature enters, it deals 1 damage to any target.
// End of the generated card header.
// Provisional (unread 64261390ab1a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AkoumBoulderfoot
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1))])
    .card();
