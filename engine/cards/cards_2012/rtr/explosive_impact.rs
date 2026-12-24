// Generated from the card store by `just card header`: notes go below the end marker.
//! Explosive Impact {5}{R}
//! Instant
//!
//! Explosive Impact deals 5 damage to any target.
// End of the generated card header.
// Provisional (unread aeffea628e0d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ExplosiveImpact
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(5))])
    .card();
