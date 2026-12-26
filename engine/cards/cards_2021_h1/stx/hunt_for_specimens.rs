// Generated from the card store by `just card header`: notes go below the end marker.
//! Hunt for Specimens {1}{B}
//! Sorcery
//!
//! Create a 1/1 black and green Pest creature token with "When this token dies, you gain 1 life."
//! Learn. (You may reveal a Lesson card you own from outside the game and put it into your hand, or
//! discard a card to draw a card.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Hunt for Specimens
static PEST: CardDef = Token::PestToken
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&gain_life(you(), 1))])
    .card();

pub static CARD: CardDef = Printed::HuntForSpecimens
    .abilities(&[Ability::spell().effect(&sequence(&[create_tokens(you(), &PEST, 1), learn()]))])
    .card()
    .creating(&[&PEST]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
