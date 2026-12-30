// Generated from the card store by `just card header`: notes go below the end marker.
//! Fatigue {1}{U}
//! Sorcery
//!
//! Target player skips their next draw step.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SKIP_DRAW: KeywordEffect = KeywordEffect::NextTime(NextTime::SkipDrawStep(target_player()));

pub static CARD: CardDef = Printed::Fatigue
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&Effect::Keyword(&SKIP_DRAW))])
    .card();
