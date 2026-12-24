// Generated from the card store by `just card header`: notes go below the end marker.
//! Pyroconvergence {4}{R}
//! Enchantment
//!
//! Whenever you cast a multicolored spell, this enchantment deals 2 damage to any target.
// End of the generated card header.
// Provisional (unread fa16f335afff, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Pyroconvergence
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Multicolored))
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(2)),
    ])
    .card();
