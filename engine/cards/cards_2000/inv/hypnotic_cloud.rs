// Generated from the card store by `just card header`: notes go below the end marker.
//! Hypnotic Cloud {1}{B}
//! Sorcery
//!
//! Kicker {4} (You may pay an additional {4} as you cast this spell.)
//! Target player discards a card. If this spell was kicked, that player discards three cards
//! instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HypnoticCloud
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&if_else(
            Condition::Paid(CastingKind::Kicker),
            &discard(target_player(), 3),
            &discard(target_player(), 1),
        ))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{4}"),
        min_x: 0,
        parts: &[],
    }])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
