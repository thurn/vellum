// Generated from the card store by `just card header`: notes go below the end marker.
//! Spontaneous Generation {3}{G}
//! Sorcery
//!
//! Create a 1/1 green Saproling creature token for each card in your hand.
// End of the generated card header.
// Provisional (unread 545858ec4e70, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Spontaneous Generation
static SAPROLING: CardDef = Token::SaprolingToken.card();

pub static CARD: CardDef = Printed::SpontaneousGeneration
    .abilities(&[Ability::spell().effect(&create_tokens_arriving(
        you(),
        &SAPROLING,
        Amount::Count(&cards_in(Zone::Hand, &Players::You, Filter::Any)),
        Arrival::NONE,
    ))])
    .card()
    .creating(&[&SAPROLING]);
