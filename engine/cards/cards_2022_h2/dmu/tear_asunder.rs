// Generated from the card store by `just card header`: notes go below the end marker.
//! Tear Asunder {1}{G}
//! Instant
//!
//! Kicker {1}{B} (You may pay an additional {1}{B} as you cast this spell.)
//! Exile target artifact or enchantment. If this spell was kicked, exile target nonland permanent
//! instead.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TearAsunder
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::permanent(Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::ENCHANTMENT),
            ]))
            .unless_paid(CastingKind::Kicker),
            TargetSpec::permanent(nonland()).if_paid(CastingKind::Kicker),
        ])
        .effect(&if_else(
            Condition::Paid(CastingKind::Kicker),
            &exile(nth_target(1)),
            &exile(target()),
        ))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{1}{B}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
