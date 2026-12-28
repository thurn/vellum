// Generated from the card store by `just card header`: notes go below the end marker.
//! Thalisse, Reverent Medium {3}{W}{B}
//! Legendary Creature — Human Cleric, 3/4
//!
//! At the beginning of each end step, create X 1/1 white Spirit creature tokens with flying, where
//! X is the number of tokens you created this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Thalisse, Reverent Medium
static SPIRIT: CardDef = Token::SpiritToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::ThalisseReverentMedium
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .where_x()
            .effect(&create_tokens_arriving(
                you(),
                &SPIRIT,
                Amount::Tally(Players::You, Tally::TokensCreated, Span::ThisTurn),
                Arrival::NONE,
            )),
    ])
    .card()
    .creating(&[&SPIRIT]);
