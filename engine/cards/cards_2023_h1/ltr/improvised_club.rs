// Generated from the card store by `just card header`: notes go below the end marker.
//! Improvised Club {1}{R}
//! Instant
//!
//! As an additional cost to cast this spell, sacrifice an artifact or creature.
//! Improvised Club deals 4 damage to any target.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SACRIFICE: CostPart =
    CostPart::sacrifice(Filter::Types(Types::ARTIFACT.union(Types::CREATURE)));

pub static CARD: CardDef = Printed::ImprovisedClub
    .additional_cost(&[SACRIFICE])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(4))])
    .card();
