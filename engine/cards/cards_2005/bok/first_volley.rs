// Generated from the card store by `just card header`: notes go below the end marker.
//! First Volley {1}{R}
//! Instant — Arcane
//!
//! First Volley deals 1 damage to target creature and 1 damage to that creature's controller.
// End of the generated card header.
// Provisional (unread 39bfbafbb013, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FirstVolley
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&deal_damage_to_target_and_its_controller::<1, 1>())])
    .card();
