// Generated from the card store by `just card header`: notes go below the end marker.
//! Roil Eruption {1}{R}
//! Sorcery
//!
//! Kicker {5} (You may pay an additional {5} as you cast this spell.)
//! Roil Eruption deals 3 damage to any target. If this spell was kicked, it deals 5 damage instead.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RoilEruption
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&if_else(
            Condition::Paid(CastingKind::Kicker),
            &deal_damage_to_any_target(5),
            &deal_damage_to_any_target(3),
        ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name), (2, Reference::It)])])
    .casting(&[CastingOption::Kicker {
        cost: mana("{5}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
