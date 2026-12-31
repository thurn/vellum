// Generated from the card store by `just card header`: notes go below the end marker.
//! Moment of Silence {W}
//! Instant
//!
//! Target player skips their next combat phase this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MomentOfSilence
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&Effect::Keyword(&KeywordEffect::NextTime(
            NextTime::SkipPhaseThisTurn(target_player(), TurnPhase::Combat),
        )))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
