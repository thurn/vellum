// Generated from the card store by `just card header`: notes go below the end marker.
//! Burst Lightning {R}
//! Instant
//!
//! Kicker {4} (You may pay an additional {4} as you cast this spell.)
//! Burst Lightning deals 2 damage to any target. If this spell was kicked, it deals 4 damage
//! instead.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BurstLightning
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&if_else(
            Condition::Paid(CastingKind::Kicker),
            &deal_damage_to_any_target(4),
            &deal_damage_to_any_target(2),
        ))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{4}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
