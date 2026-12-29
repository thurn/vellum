// Generated from the card store by `just card header`: notes go below the end marker.
//! Gush {4}{U}
//! Instant
//!
//! You may return two Islands you control to their owner's hand rather than pay this spell's mana
//! cost.
//! Draw two cards.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Gush
    .abilities(&[Ability::spell().effect(&draw(you(), 2))])
    .casting(&[CastingOption::Alternative {
        condition: None,
        cost: ManaCost::NONE,
        parts: &[CostPart::Chosen(
            CostAction::ReturnToHand,
            Chosen {
                zone: Zone::Battlefield,
                filter: Filter::Subtype(Subtype::Island),
                other: false,
                measure: Measure::Count(2),
            },
        )],
    }])
    .card();
