// Generated from the card store by `just card header`: notes go below the end marker.
//! Scorching Spear {R}
//! Sorcery
//!
//! Scorching Spear deals 1 damage to any target.
// End of the generated card header.
// Provisional (unread 07342a368a09, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScorchingSpear
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1))])
    .card();
