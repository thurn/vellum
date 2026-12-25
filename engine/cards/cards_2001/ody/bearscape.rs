// Generated from the card store by `just card header`: notes go below the end marker.
//! Bearscape {1}{G}{G}
//! Enchantment
//!
//! {1}{G}, Exile two cards from your graveyard: Create a 2/2 green Bear creature token.
// End of the generated card header.
// Provisional (unread 6e63608717b3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Bearscape
static BEAR: CardDef = Token::BearToken.card();

pub static CARD: CardDef = Printed::Bearscape
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}{G}"),
        &[CostPart::exile(2, Zone::Graveyard, Filter::Any)],
    ))
    .effect(&create_tokens(you(), &BEAR, 1))])
    .card()
    .creating(&[&BEAR]);
