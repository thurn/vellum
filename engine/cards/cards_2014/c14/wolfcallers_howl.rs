// Generated from the card store by `just card header`: notes go below the end marker.
//! Wolfcaller's Howl {3}{G}
//! Enchantment
//!
//! At the beginning of your upkeep, create X 2/2 green Wolf creature tokens, where X is the number
//! of your opponents with four or more cards in hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Wolfcaller's Howl
static WOLF: CardDef = Token::WolfToken.card();

pub static CARD: CardDef = Printed::WolfcallersHowl
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .where_x()
            .effect(&create_tokens_arriving(
                you(),
                &WOLF,
                Amount::PlayersWho(
                    Players::EachOpponent,
                    &Condition::Compare(
                        Amount::Count(&hand_of(&Players::You)),
                        Comparison::AtLeast,
                        Amount::Fixed(4),
                    ),
                ),
                Arrival::NONE,
            )),
    ])
    .card()
    .creating(&[&WOLF]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
