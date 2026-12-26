// Generated from the card store by `just card header`: notes go below the end marker.
//! Prohibit {1}{U}
//! Instant
//!
//! Kicker {2} (You may pay an additional {2} as you cast this spell.)
//! Counter target spell if its mana value is 2 or less. If this spell was kicked, counter that
//! spell if its mana value is 4 or less instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Prohibit
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&if_else(
            Condition::Paid(CastingKind::Kicker),
            &if_then(
                Condition::Is(target(), mana_value_at_most(4)),
                &counter(target()),
            ),
            &if_then(
                Condition::Is(target(), mana_value_at_most(2)),
                &counter(target()),
            ),
        ))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{2}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
