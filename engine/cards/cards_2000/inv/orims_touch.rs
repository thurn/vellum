// Generated from the card store by `just card header`: notes go below the end marker.
//! Orim's Touch {W}
//! Instant
//!
//! Kicker {1} (You may pay an additional {1} as you cast this spell.)
//! Prevent the next 2 damage that would be dealt to any target this turn. If this spell was kicked,
//! prevent the next 4 damage that would be dealt to that permanent or player this turn instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OrimsTouch
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&if_else(
            Condition::Paid(CastingKind::Kicker),
            &prevent_next_damage_to_any_target(4),
            &prevent_next_damage_to_any_target(2),
        ))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{1}"),
        min_x: 0,
        parts: &[],
    }])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
