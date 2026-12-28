// Generated from the card store by `just card header`: notes go below the end marker.
//! Highly Illogical {1}{U}
//! Instant
//!
//! Kicker {1}{U} (You may pay an additional {1}{U} as you cast this spell.)
//! Counter target spell with mana value 2 or less. If this spell was kicked, instead counter target
//! spell.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HighlyIllogical
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::one(TargetKind::Spell, mana_value_at_most(2))
                .unless_paid(CastingKind::Kicker),
            TargetSpec::spell().if_paid(CastingKind::Kicker),
        ])
        .effect(&if_else(
            Condition::Paid(CastingKind::Kicker),
            &counter(nth_target(1)),
            &counter(target()),
        ))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{1}{U}"),
        min_x: 0,
        parts: &[],
    }])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
