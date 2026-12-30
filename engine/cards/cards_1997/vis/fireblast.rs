// Generated from the card store by `just card header`: notes go below the end marker.
//! Fireblast {4}{R}{R}
//! Instant
//!
//! You may sacrifice two Mountains rather than pay this spell's mana cost.
//! Fireblast deals 4 damage to any target.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Fireblast
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(4))])
    .casting(&[CastingOption::Alternative {
        condition: None,
        cost: ManaCost::NONE,
        parts: &[CostPart::sacrifice_n(Filter::Subtype(Subtype::Mountain), 2)],
    }])
    .card();
