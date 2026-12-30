// Generated from the card store by `just card header`: notes go below the end marker.
//! Thwart {2}{U}{U}
//! Instant
//!
//! You may return three Islands you control to their owner's hand rather than pay this spell's mana
//! cost.
//! Counter target spell.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Return three Islands you control to their owner's hand".
const THREE_ISLANDS: CostPart = CostPart::Chosen(
    CostAction::ReturnToHand,
    Chosen {
        zone: Zone::Battlefield,
        filter: Filter::All(&[Filter::Subtype(Subtype::Island), yours()]),
        other: false,
        measure: Measure::Count(3),
    },
);

pub static CARD: CardDef = Printed::Thwart
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&counter(target()))])
    .casting(&[CastingOption::Alternative {
        condition: None,
        cost: ManaCost::NONE,
        parts: &[THREE_ISLANDS],
    }])
    .card();
