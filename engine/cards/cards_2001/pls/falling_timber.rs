// Generated from the card store by `just card header`: notes go below the end marker.
//! Falling Timber {2}{G}
//! Instant
//!
//! Kicker—Sacrifice a land. (You may sacrifice a land in addition to any other costs as you cast
//! this spell.)
//! Prevent all combat damage target creature would deal this turn. If this spell was kicked,
//! prevent all combat damage another target creature would deal this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FallingTimber
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::creature(),
            TargetSpec::creature()
                .distinct()
                .if_paid(CastingKind::Kicker),
        ])
        .effect(&sequence(&[
            prevent_all_combat_damage(target(), PreventSide::By),
            if_then(
                Condition::Paid(CastingKind::Kicker),
                &prevent_all_combat_damage(nth_target(1), PreventSide::By),
            ),
        ]))])
    .casting(&[CastingOption::Kicker {
        cost: ManaCost::NONE,
        min_x: 0,
        parts: &[CostPart::sacrifice(land())],
    }])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
