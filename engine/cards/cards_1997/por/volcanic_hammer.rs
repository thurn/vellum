// Generated from the card store by `just card header`: notes go below the end marker.
//! Volcanic Hammer {1}{R}
//! Sorcery
//!
//! Volcanic Hammer deals 3 damage to any target.
// End of the generated card header.
// Provisional (unread 774642ab492a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VolcanicHammer
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(3))])
    .card();
