// Generated from the card store by `just card header`: notes go below the end marker.
//! Hornet Sting {G}
//! Instant
//!
//! Hornet Sting deals 1 damage to any target.
// End of the generated card header.
// Provisional (unread f19901d7da04, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HornetSting
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1))])
    .card();
