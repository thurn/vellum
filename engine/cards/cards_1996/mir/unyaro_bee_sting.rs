// Generated from the card store by `just card header`: notes go below the end marker.
//! Unyaro Bee Sting {3}{G}
//! Sorcery
//!
//! Unyaro Bee Sting deals 2 damage to any target.
// End of the generated card header.
// Provisional (unread 1f4001404721, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnyaroBeeSting
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(2))])
    .card();
