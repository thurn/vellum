// Generated from the card store by `just card header`: notes go below the end marker.
//! Nebula Dragon {6}{R}
//! Creature — Dragon, 4/4
//!
//! Flying
//! When this creature enters, it deals 3 damage to any target.
// End of the generated card header.
// Provisional (unread 0b15e694597e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NebulaDragon
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(3))])
    .card();
