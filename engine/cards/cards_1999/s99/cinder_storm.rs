// Generated from the card store by `just card header`: notes go below the end marker.
//! Cinder Storm {6}{R}
//! Sorcery
//!
//! Cinder Storm deals 7 damage to any target.
// End of the generated card header.
// Provisional (unread 1317734d0142, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CinderStorm
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(7))])
    .card();
