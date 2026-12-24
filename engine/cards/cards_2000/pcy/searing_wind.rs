// Generated from the card store by `just card header`: notes go below the end marker.
//! Searing Wind {8}{R}
//! Instant
//!
//! Searing Wind deals 10 damage to any target.
// End of the generated card header.
// Provisional (unread 6dc25174d810, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SearingWind
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(10))])
    .card();
