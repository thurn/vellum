// Generated from the card store by `just card header`: notes go below the end marker.
//! Revenge of the Rats {2}{B}{B}
//! Sorcery
//!
//! Create a tapped 1/1 black Rat creature token for each creature card in your graveyard.
//! Flashback {2}{B}{B} (You may cast this card from your graveyard for its flashback cost. Then
//! exile it.)
// End of the generated card header.
// Phase draft 8d04427191f7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
