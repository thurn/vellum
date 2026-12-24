// Generated from the card store by `just card header`: notes go below the end marker.
//! Open Fire {2}{R}
//! Instant
//!
//! Open Fire deals 3 damage to any target.
// End of the generated card header.
// Provisional (unread 03297b0ec448, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OpenFire
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(3))])
    .card();
