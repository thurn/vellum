// Generated from the card store by `just card header`: notes go below the end marker.
//! Words of Wilding {2}{G}
//! Enchantment
//!
//! {1}: The next time you would draw a card this turn, create a 2/2 green Bear creature token
//! instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static BEAR: CardDef = Token::BearToken.card();

pub static CARD: CardDef = Printed::WordsOfWilding
    .abilities(&[Ability::activated(Cost::mana(mana("{1}")))
        .effect(&replace_next_draw(you(), &create_tokens(you(), &BEAR, 1)))])
    .card()
    .creating(&[&BEAR]);
