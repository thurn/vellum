// Generated from the card store by `just card header`: notes go below the end marker.
//! Vulshok Sorcerer {1}{R}{R}
//! Creature — Human Shaman Sorcerer, 1/1
//!
//! Haste
//! {T}: This creature deals 1 damage to any target.
// End of the generated card header.
// Provisional (unread 573cb36e46da, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VulshokSorcerer
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1))])
    .card();
