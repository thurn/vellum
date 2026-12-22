// Generated from the card store by `just card header`: notes go below the end marker.
//! Pyroconvergence {4}{R}
//! Enchantment
//!
//! Whenever you cast a multicolored spell, this enchantment deals 2 damage to any target.
// End of the generated card header.
// Phase draft fa16f335afff: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Pyroconvergence
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Multicolored))
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(2)),
    ])
    .card();
