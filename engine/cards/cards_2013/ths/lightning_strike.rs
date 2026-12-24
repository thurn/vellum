// Generated from the card store by `just card header`: notes go below the end marker.
//! Lightning Strike {1}{R}
//! Instant
//!
//! Lightning Strike deals 3 damage to any target.
// End of the generated card header.
// Provisional (unread f15fcb453f7e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LightningStrike
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(3))])
    .card();
