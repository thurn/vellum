// Generated from the card store by `just card header`: notes go below the end marker.
//! Reality Hemorrhage {1}{R}
//! Instant
//!
//! Devoid (This card has no color.)
//! Reality Hemorrhage deals 2 damage to any target.
// End of the generated card header.
// Provisional (unread 2f99a5d840f8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RealityHemorrhage
    .keywords(Keywords::DEVOID)
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(2))])
    .card();
