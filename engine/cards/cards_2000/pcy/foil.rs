// Generated from the card store by `just card header`: notes go below the end marker.
//! Foil {2}{U}{U}
//! Instant
//!
//! You may discard an Island card and another card rather than pay this spell's mana cost.
//! Counter target spell.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Foil
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&counter(target()))])
    .casting(&[CastingOption::Alternative {
        condition: None,
        cost: ManaCost::NONE,
        parts: &[
            CostPart::discard(Filter::Subtype(Subtype::Island)),
            CostPart::discard(Filter::Any),
        ],
    }])
    .card();
