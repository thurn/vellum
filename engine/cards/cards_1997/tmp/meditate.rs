// Generated from the card store by `just card header`: notes go below the end marker.
//! Meditate {2}{U}
//! Instant
//!
//! Draw four cards. You skip your next turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SKIP_TURN: KeywordEffect = KeywordEffect::NextTime(NextTime::SkipTurn(you()));

pub static CARD: CardDef = Printed::Meditate
    .abilities(&[Ability::spell().effect(&sequence(&[
        draw(you(), 4),
        Effect::Keyword(&SKIP_TURN),
    ]))])
    .wordings(&[Wording::of(0).says_you()])
    .card();
