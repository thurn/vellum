// Generated from the card store by `just card header`: notes go below the end marker.
//! Chandra's Outrage {2}{R}{R}
//! Instant
//!
//! Chandra's Outrage deals 4 damage to target creature and 2 damage to that creature's controller.
// End of the generated card header.
// Provisional (unread ee58b1b88034, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChandrasOutrage
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&deal_damage_to_target_and_its_controller::<4, 2>())])
    .card();
