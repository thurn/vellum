// Generated from the card store by `just card header`: notes go below the end marker.
//! Unfriendly Fire {4}{R}
//! Instant
//!
//! Unfriendly Fire deals 4 damage to any target.
// End of the generated card header.
// Provisional (unread 204684f1aaa6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnfriendlyFire
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(4))])
    .card();
