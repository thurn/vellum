// Generated from the card store by `just card header`: notes go below the end marker.
//! Rushing River {2}{U}
//! Instant
//!
//! Kicker—Sacrifice a land. (You may sacrifice a land in addition to any other costs as you cast
//! this spell.)
//! Return target nonland permanent to its owner's hand. If this spell was kicked, return another
//! target nonland permanent to its owner's hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NONLAND: Filter = Filter::Not(&Filter::Types(Types::LAND));

pub static CARD: CardDef = Printed::RushingRiver
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::permanent(NONLAND),
            TargetSpec::permanent(NONLAND)
                .distinct()
                .if_paid(CastingKind::Kicker),
        ])
        .effect(&sequence(&[
            return_to_hand(target()),
            if_then(
                Condition::Paid(CastingKind::Kicker),
                &return_to_hand(nth_target(1)),
            ),
        ]))])
    .casting(&[CastingOption::Kicker {
        cost: ManaCost::NONE,
        min_x: 0,
        parts: &[CostPart::sacrifice(Filter::Types(Types::LAND))],
    }])
    .card();
