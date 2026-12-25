// Generated from the card store by `just card header`: notes go below the end marker.
//! Explosive Singularity {8}{R}{R}
//! Sorcery
//!
//! As an additional cost to cast this spell, you may tap any number of untapped creatures you
//! control. This spell costs {1} less to cast for each creature tapped this way.
//! Explosive Singularity deals 10 damage to any target.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ExplosiveSingularity
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(10))])
    .casting(&[CastingOption::ReducingTap {
        filter: creature(),
        less: 1,
    }])
    .card();
