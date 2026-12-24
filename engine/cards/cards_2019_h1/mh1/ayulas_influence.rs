// Generated from the card store by `just card header`: notes go below the end marker.
//! Ayula's Influence {G}{G}{G}
//! Enchantment
//!
//! Discard a land card: Create a 2/2 green Bear creature token.
// End of the generated card header.
// Provisional (unread 5f3a2ae69880, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Ayula's Influence
static BEAR: CardDef = Token::BearToken.card();

pub static CARD: CardDef = Printed::AyulasInfluence
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::discard(Filter::Types(
            Types::LAND,
        ))]))
        .effect(&create_tokens(you(), &BEAR, 1)),
    ])
    .card()
    .creating(&[&BEAR]);
