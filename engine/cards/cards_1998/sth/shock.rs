// Generated from the card store by `just card header`: notes go below the end marker.
//! Shock {R}
//! Instant
//!
//! Shock deals 2 damage to any target.
// End of the generated card header.
// Provisional (unread 01a386f985c0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Shock
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(2))])
    .card();
