// Generated from the card store by `just card header`: notes go below the end marker.
//! Searing Spear {1}{R}
//! Instant
//!
//! Searing Spear deals 3 damage to any target.
// End of the generated card header.
// Provisional (unread 0d872e67e1e7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SearingSpear
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(3))])
    .card();
