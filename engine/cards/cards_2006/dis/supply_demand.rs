// Generated from the card store by `just card header`: notes go below the end marker.
//! Supply {X}{G}{W}
//! Sorcery
//!
//! Create X 1/1 green Saproling creature tokens.
//!
//! Demand {1}{W}{U}
//! Sorcery
//!
//! Search your library for a multicolored card, reveal it, put it into your hand, then shuffle.
// End of the generated card header.
// Provisional (unread f8b024c646d1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Supply // Demand
static SAPROLING: CardDef = Token::SaprolingToken.card();

pub static CARD: CardDef = card_with_shape(
    Card::SupplyDemand,
    PrintedShape::Supply,
    &[
        Printed::Supply.abilities(&[Ability::spell().effect(&create_tokens_arriving(
            you(),
            &SAPROLING,
            Amount::X,
            Arrival::NONE,
        ))]),
        Printed::Demand.abilities(&[Ability::spell().effect(&search(
            you(),
            Filter::Multicolored,
            Found::RevealToHand,
        ))]),
    ],
)
.creating(&[&SAPROLING]);
