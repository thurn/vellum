// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Gathering {2}{R}
//! Sorcery
//!
//! Create a number of 1/1 red Goblin creature tokens equal to two plus the number of cards named
//! Goblin Gathering in your graveyard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Goblin Gathering
static GOBLIN: CardDef = Token::GoblinToken.card();

pub static CARD: CardDef = Printed::GoblinGathering
    .abilities(&[Ability::spell().effect(&create_tokens_arriving(
        you(),
        &GOBLIN,
        Amount::Plus(
            2,
            &Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::Named("Goblin Gathering"),
            )),
        ),
        Arrival::NONE,
    ))])
    .card()
    .creating(&[&GOBLIN]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
