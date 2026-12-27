// Generated from the card store by `just card header`: notes go below the end marker.
//! Stonehorn Dignitary {3}{W}
//! Creature — Rhino Soldier, 1/4
//!
//! When this creature enters, target opponent skips their next combat phase.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SKIP_COMBAT: KeywordEffect =
    KeywordEffect::NextTime(NextTime::SkipPhase(target_player(), TurnPhase::Combat));

pub static CARD: CardDef = Printed::StonehornDignitary
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&const { TargetSpec::opponent() })
        .effect(&Effect::Keyword(&SKIP_COMBAT))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
