// Generated from the card store by `just card header`: notes go below the end marker.
//! Firebending Lesson {R}
//! Instant — Lesson
//!
//! Kicker {4} (You may pay an additional {4} as you cast this spell.)
//! Firebending Lesson deals 2 damage to target creature. If this spell was kicked, it deals 5
//! damage to that creature instead.
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FirebendingLesson
    .casting(&[CastingOption::Kicker {
        cost: mana("{4}"),
        min_x: 0,
        parts: &[],
    }])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&if_else(
            Condition::Paid(CastingKind::Kicker),
            &Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(5),
            },
            &Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(2),
            },
        ))])
    .card();
