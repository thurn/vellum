// Generated from the card store by `just card header`: notes go below the end marker.
//! Rhonas's Last Stand {G}{G}
//! Sorcery
//!
//! Create a 5/4 green Snake creature token. Lands you control don't untap during your next untap
//! step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Rhonas's Last Stand
static SNAKE: CardDef = Token::SnakeTokenG54.card();

pub static CARD: CardDef = Printed::RhonassLastStand
    .abilities(&[Ability::spell().effect(&sequence(&[
        create_tokens(you(), &SNAKE, 1),
        Effect::Keyword(&KeywordEffect::NextTime(NextTime::KeepTapped(
            you(),
            Types::LAND,
        ))),
    ]))])
    .card()
    .creating(&[&SNAKE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
