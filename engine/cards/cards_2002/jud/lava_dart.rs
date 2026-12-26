// Generated from the card store by `just card header`: notes go below the end marker.
//! Lava Dart {R}
//! Instant
//!
//! Lava Dart deals 1 damage to any target.
//! Flashback—Sacrifice a Mountain. (You may cast this card from your graveyard for its flashback
//! cost. Then exile it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LavaDart
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1))])
    .casting(&[CastingOption::Flashback {
        cost: ManaCost::NONE,
        parts: &[CostPart::sacrifice(Filter::Subtype(Subtype::Mountain))],
    }])
    .card();
