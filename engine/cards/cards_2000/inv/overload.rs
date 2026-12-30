// Generated from the card store by `just card header`: notes go below the end marker.
//! Overload {R}
//! Instant
//!
//! Kicker {2} (You may pay an additional {2} as you cast this spell.)
//! Destroy target artifact if its mana value is 2 or less. If this spell was kicked, destroy that
//! artifact if its mana value is 5 or less instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Overload
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::Types(Types::ARTIFACT)))
        .effect(&if_else(
            Condition::Paid(CastingKind::Kicker),
            &if_then(
                Condition::Is(target(), mana_value_at_most(5)),
                &destroy(target()),
            ),
            &if_then(
                Condition::Is(target(), mana_value_at_most(2)),
                &destroy(target()),
            ),
        ))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{2}"),
        min_x: 0,
        parts: &[],
    }])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
