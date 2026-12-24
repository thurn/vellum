// Generated from the card store by `just card header`: notes go below the end marker.
//! Revenge of the Rats {2}{B}{B}
//! Sorcery
//!
//! Create a tapped 1/1 black Rat creature token for each creature card in your graveyard.
//! Flashback {2}{B}{B} (You may cast this card from your graveyard for its flashback cost. Then
//! exile it.)
// End of the generated card header.
// Provisional (unread 8d04427191f7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Revenge of the Rats
static RAT: CardDef = Token::RatToken.card();

pub static CARD: CardDef = Printed::RevengeOfTheRats
    .abilities(&[Ability::spell().effect(&create_tokens_arriving(
        you(),
        &RAT,
        Amount::Count(&cards_in(
            Zone::Graveyard,
            &Players::You,
            Filter::Types(Types::CREATURE),
        )),
        Arrival::TAPPED,
    ))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{2}{B}{B}"),
        parts: &[],
    }])
    .card()
    .creating(&[&RAT]);
