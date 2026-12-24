// Generated from the card store by `just card header`: notes go below the end marker.
//! Blisterstick Shaman {2}{R}
//! Creature — Goblin Shaman, 2/1
//!
//! When this creature enters, it deals 1 damage to any target.
// End of the generated card header.
// Provisional (unread be6e708bc84f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlisterstickShaman
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1))])
    .card();
