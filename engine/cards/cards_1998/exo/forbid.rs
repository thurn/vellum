// Generated from the card store by `just card header`: notes go below the end marker.
//! Forbid {1}{U}{U}
//! Instant
//!
//! Buyback—Discard two cards. (You may discard two cards in addition to any other costs as you cast
//! this spell. If you do, put this card into your hand as it resolves.)
//! Counter target spell.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Forbid
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&counter(target()))])
    .casting(&[CastingOption::BuybackParts {
        cost: ManaCost::NONE,
        parts: &[CostPart::Chosen(
            CostAction::Discard,
            Chosen {
                zone: Zone::Hand,
                filter: Filter::Any,
                other: false,
                measure: Measure::Count(2),
            },
        )],
    }])
    .card();
