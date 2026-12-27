// Generated from the card store by `just card header`: notes go below the end marker.
//! Shard Volley {R}
//! Instant
//!
//! As an additional cost to cast this spell, sacrifice a land.
//! Shard Volley deals 3 damage to any target.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShardVolley
    .additional_cost(&[CostPart::sacrifice(land())])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(3))])
    .card();
