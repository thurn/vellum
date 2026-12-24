// Generated from the card store by `just card header`: notes go below the end marker.
//! Preening Champion {2}{U}
//! Creature — Bird Knight, 2/2
//!
//! Flying
//! When this creature enters, create a 1/1 blue and red Elemental creature token.
// End of the generated card header.
// Provisional (unread 45ad83c08887, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Preening Champion
static ELEMENTAL: CardDef = Token::ElementalTokenUr.card();

pub static CARD: CardDef = Printed::PreeningChampion
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&create_tokens(you(), &ELEMENTAL, 1))])
    .card()
    .creating(&[&ELEMENTAL]);
