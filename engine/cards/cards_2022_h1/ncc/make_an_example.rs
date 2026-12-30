// Generated from the card store by `just card header`: notes go below the end marker.
//! Make an Example {3}{B}
//! Sorcery
//!
//! Each opponent separates the creatures they control into two piles. For each opponent, you choose
//! one of their piles. Each opponent sacrifices the creatures in their chosen pile. (Piles can be
//! empty.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::ChoiceEffect;

pub static CARD: CardDef = Printed::MakeAnExample
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::Choice(ChoiceEffect::SeparatePermanents {
            separator: Players::EachOpponent,
            whose: Players::EachOpponent,
            among: creature(),
            chooser: Players::You,
            consequence: Some(vellum_card::prompt::PileConsequence::Sacrifice),
        }),
        sacrifice(those()),
    ]))])
    .card();
